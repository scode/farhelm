# Keep configuration transfer failures visible through cancellation and close

## Settled request

- **Keep configuration transfer failures visible through cancellation and close.** Cancelling the file picker keeps the
  previous result until another file check starts. Use the page's events for completion. Test that Settings records an
  export or import-check failure before resuming a waiting close. Earlier finished failures must not block a later
  close. From plan `config-transfer-follow-ups`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/settings/transfer.rs`, keep the Import card's result through Choosing and cancellation.
Clear it at the transition to Inspecting, with the new progress line. Preserve real panel errors, preflight refusals,
dropped-panel notices and opt-in locks.

Use the page's subscribed `LineEvent` path for settlement in place of the direct dialog update in `settled`. Have
Settings consume the outcome before resuming the close in `settings/editing.rs`, after page updates and without
re-entering it. Emit a distinct completion after the line event, even for success without a line. Keep close held until
the subscriber in `settings.rs` consumes completion and records any refusal through `close_settled`. A queued operation
notification must not find an idle page in between. Preserve confirmed replacement's own settlement. Associate a refusal
with the close actually waiting on that work. Preserve input cancellation, the import confirmation and the independent
unseen export guard. A previously seen export failure or finished inspection failure must not veto a later close.

Drive the actual subscription in `settings/transfer_tests.rs`. Cancel after an earlier result, then start another check.
Hold export and inspection separately, request close, release failure and verify the recorded result and destination
before any continuation, even before paint. Cover success, intervening input, a later close after a finished failure,
and an unseen export that still needs showing.

## Execution

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest Git worktree or jj workspace, including a Git file. On
mismatch stop before writing anything, including the log. Report the need to start inside Farhelm. Resolve project paths
from that root.

Follow `plans/.agents/executing.md`, “Executing one plan”, and `plans/.agents/outside-files.md`, “Files outside the
repository”. After claiming, resolve `plan/order-configuration-transfer-results` with
`cargo xtask records path plan/order-configuration-transfer-results`. Invoke `agent-resumeable` on the absolute path of
its `log.md`. Start fresh if absent. Otherwise read it all, reconcile with the current goal, Decisions, VCS and open
PRs, and resume after the step 7 check. Keep handoff material in the record's `notes/`.

Immediately after log setup, before any delegation, follow the binding Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve its bundled `scripts/watchdog` with `realpath`. Put
`farhelm-plan-order-configuration-transfer-results-watchdog.json` in the executing checkout's parent directory, outside
the record. Reconcile old handles and prove alert, death and stale detection on disposable five-second runs each
session. Arm observer before sampler using the harness mechanism, or log the prescribed background fallback. Sample
every 60 seconds at default thresholds across checkout, home, system temporary directory, status directory, session
workspace and any additional build or worktree filesystems. Log handles, paths and delivery method and carry them
through handoffs. Check before each launch and at boundaries. Pause launches on shortages or failed monitoring until
restored and checked, reclaim only owned resources, log unresolved blockers and stop owned monitors at close.

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider same-model, same-effort help when
useful, isolating concurrent writers in separate workspaces. Own integration and all PRs. Use native agents or
`scode-harness-shellout` when needed. The specified PR gate and `plans/AGENTS.md`, “Sub-agents this file requires”
(resume check, blocked-question and report cold reads, spec compliance and applicable final wording review) retain their
prescribed assignments.

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/order-configuration-transfer-results/<nn>-<short-name>`.
Restructure the owning PR for corrections, including earlier runs. Verify the claim with `queue status` and push records
before every bookmark push per step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`,
website docs and screenshot specs alone. In the last code PR remove the covered `TODO.md` entry. Remove any open
`review_feedback_queue/` item explicitly fixed in the PR fixing it, following its instructions.

Apply `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Run the focused regressions
and applicable structural checks. Before finishing each PR commission one fresh-context **Opus high** review with no
author conversation. Supply the actual root, bookmark or range, request, acceptance criteria, named findings file and,
for tests, `.agents/test-authoring.md` verbatim. Require a read-only review for correctness, omissions, broken
invariants, design fit, simpler alternatives and idiomatic code. Write only findings, most severe first with file,
quoted code, problem and smallest fix. Touch no VCS state. Resolve findings before proceeding.

Before a substantial departure or another round of repeated repairs, get a fresh review at your own model and effort.
Supply the request, decisions, outline, diff, proposed departure, need and rejected simpler option. Use this charter,
also bounding any delegates to the agreed outline.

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

Log consequential decisions and alternatives as DECISION. Drop unnecessary machinery. Never ask questions or offer
extras in conversation. Decide routine forks within scope. For a new mechanism outside scope, weakened guarantee,
omitted requirement or missing authorization, leave dependent work undone, report the dependency and checks at handoff,
finish independent work and block per step 10 unless a settled fallback covers it. Put caveats and possible follow-ups
in the report. Done means all required PRs are open drafts, gated, jointly satisfy the goal and meet the latest
Decisions. Delivery and close follow under steps 11 and 12.

## Spec compliance

### Must honor

- R-0GZCQ surface failures before dismissal.
- R-039HR preserve invalid-path refusals.
- R-97RYH report dropped actions.
- R-EV4ZQ preserve lines on section switches.
- R-NR1D5 wait, stop on an awaited refusal and respect newer input.
- R-818J3 preserve import blockers, choice precedence and moved-on handling.
- R-NS0X3 preserve the unseen export check on Close and Discard.
- R-MBG7X preserve it after Save.
- R-JAXZF retain normal return focus.
- R-56SP9 respect newer questions.
- R-4ZHP5 keep the save sequence.
- R-4EZSC resume only after follow-up.
- R-5QYXT preserve unowned preference notifications.
- R-FCTN5 reveal the failed card and line.
- R-6EQWQ keep visibility distinct from recording the failure.
- R-JT9J7 keep results with their cards.
- R-YBFYG preserve separate task lifetimes.
- R-PFA82 retire stale callbacks across reset.
- R-0M22M use child events for settlement.
- R-51X61 check the focus coordinator.
- R-8E0C9 use the right input mark.
- R-V4P1S leave later input alone.
- R-D49ES preserve the inspected-file confirmation.
- R-4PAGG start on Cancel.
- R-2805S leave unrelated questions open.
- R-GTD84 keep export opt-ins intact.
- R-07RYQ retain escaped results.
- R-R6TZG expose status and busy controls.
- R-DBKX9 keep the dismissal hook.
- R-KB711 keep Close and Escape together.
- R-YNWCW count covering approval cards.
- R-N05K3 use seeded scheduling.
- R-HSMRA use in-process fakes.
- R-RQX27 exercise the production path.
- R-T7BJX flush outside window updates and render before UI queries.
- R-6A4K7 request redraw outside prepaint.

### Must change

In the fix PR extend R-5YFKT in `CONTRACT/settings-and-preferences.md` directly from the settled request. The summary
says “Each card shows its own progress and results” and detail says “cancelling the panel says nothing.” Keep both and
add to summary and detail “Opening or cancelling the file picker keeps the previous Import result. Starting another file
check clears it.”

### Concern checks

R-3BX7G and R-6D400 are negative. Neither supervisor nor host wire changes. R-ZM4W8 and R-QMPWJ are negative. No stored
format, field meaning, default, snapshot, restart guarantee or live session upgrade requirement changes. R-RDJKN and
R-C5698 are negative. Release site, web, installer, updater and Mac bundle stay untouched. No agent CLI or terminal
contract changes. No new connections, credentials, trust decisions, destructive actions or harness or provider branches.

At step 11 of `plans/.agents/executing.md`, “Executing one plan”, run one spec-compliance review of the whole stack from
the step 6 base to tip. Apply `.agents/spec-compliance-review.md`, “Repeating a review”. Block on any unlisted rule
change needing the maintainer without a covering decision. Verified local text and spec corrections do not restart
ordinary code review, scope reassessment or unaffected runtime checks.

## Release note

No release note now; ask during the release.
