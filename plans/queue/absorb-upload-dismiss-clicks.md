# Keep repeated Dismiss clicks out of the session underneath

## Settled request

- **Keep repeated Dismiss clicks out of the session underneath.** Absorb follow-on clicks after the strip collapses in
  terminal and chat so a double-click cannot select text or overwrite the clipboard. Accept the next independent click
  immediately. From plan `file-transfer-errors-and-banners`.

## Implementation and acceptance

Pass the existing surface guard through `direct_agent/view.rs` and the terminal caller to the shared Strip in
`terminal/attachments.rs`. Keep button activation semantics and the drawn-message cutoff. Reuse the sequence handling in
`crates/gui/farhelm-gui/src/terminal/disclosure.rs` (`MessagePresses`) and the existing terminal and chat guards in
`terminal/attached.rs` and `direct_agent/links.rs` under the same source root. Arm on actual pointer dismissal and keep
the guard alive on the surface after the strip disappears. Cover the region exposed by collapse, including chat's
new-lines pill. Window capture must still observe movement of intent. Check live guard state on stale frames and end
protection even when another control takes the fresh press. Consume subsequent presses and their effects through
release, including a third click. The next independent press must disarm and pass through in the same event. Avoid
timers, global input suppression and arming on keyboard dismissal.

Drive real press, release, layout change and repeated clicks in terminal and chat. Verify the strip retires once with no
underlying selection, clipboard write, link activation or terminal mouse input. Start an independent gesture immediately
and prove normal selection and copy still work, including an ordinary double-click. Keep scrolling, unrelated notices
and focus behavior intact.

## Execution

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest Git worktree or jj workspace, including a Git file. On
mismatch stop before writing anything, including the log. Report the need to start inside Farhelm. Resolve project paths
from that root.

Follow `plans/.agents/executing.md`, “Executing one plan”, and `plans/.agents/outside-files.md`, “Files outside the
repository”. After claiming, resolve `plan/absorb-upload-dismiss-clicks` with
`cargo xtask records path plan/absorb-upload-dismiss-clicks`. Invoke `agent-resumeable` on the absolute path of its
`log.md`. Start fresh if absent. Otherwise read it all, reconcile with the current goal, Decisions, VCS and open PRs,
and resume after the step 7 check. Keep handoff material in the record's `notes/`.

Immediately after log setup, before any delegation, follow the binding Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve its bundled `scripts/watchdog` with `realpath`. Put
`farhelm-plan-absorb-upload-dismiss-clicks-watchdog.json` in the executing checkout's parent directory, outside the
record. Reconcile old handles and prove alert, death and stale detection on disposable five-second runs each session.
Arm observer before sampler using the harness mechanism, or log the prescribed background fallback. Sample every 60
seconds at default thresholds across checkout, home, system temporary directory, status directory, session workspace and
any additional build or worktree filesystems. Log handles, paths and delivery method and carry them through handoffs.
Check before each launch and at boundaries. Pause launches on shortages or failed monitoring until restored and checked,
reclaim only owned resources, log unresolved blockers and stop owned monitors at close.

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider same-model, same-effort help when
useful, isolating concurrent writers in separate workspaces. Own integration and all PRs. Use native agents or
`scode-harness-shellout` when needed. The specified PR gate and `plans/AGENTS.md`, “Sub-agents this file requires”
(resume check, blocked-question and report cold reads, spec compliance and applicable final wording review) retain their
prescribed assignments.

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/absorb-upload-dismiss-clicks/<nn>-<short-name>`. Restructure the
owning PR for corrections, including earlier runs. Verify the claim with `queue status` and push records before every
bookmark push per step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs and
screenshot specs alone. In the last code PR remove the covered `TODO.md` entry. Remove any open `review_feedback_queue/`
item explicitly fixed in the PR fixing it, following its instructions.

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

- R-8E0C9 counts later presses as moving on.
- R-RXA7R keeps Mac activation separate.
- R-S0XCJ restores home when focus disappears.
- R-QTNR6 leaves existing focus alone.
- R-W4PPP keeps keyboard scrolling.
- R-DYVZK preserves transfers and interruption reports.
- R-FSQB0 keeps shown paths available for Copy until dismissed.
- R-G9KB0 protects unseen completions.
- R-YT23K keeps named guards effective across early input.
- R-QGTVP preserves button, drag and wheel ownership.
- R-GJ3JZ preserves the existing top-line exception.
- R-6YTCT keeps uploads and carried messages independent of the view.
- R-DVRZ1 preserves terminal gesture cancellation and reporting.
- R-D132T copies genuine selections.
- R-TASG4 re-copies identical completed selections.
- R-MMYJW keeps ordinary link series to one open.
- R-VSRPH retains web link settings.
- R-Y6G4A keeps drags from opening links.
- R-5QGED preserves drag guidance.
- R-CVZHA lets the next terminal press retire guidance.
- R-Z6HX9 preserves chat links and copy.
- R-NFHM0 preserves chat gesture cancellation.
- R-NZ6AQ preserves tracked whole-row copy.
- R-Q76YA preserves following and intentional pill clicks.
- R-7Q1B1 keeps chat upload controls and scrolling reachable.
- R-40VYY forwards chat home focus appropriately.
- R-CEG08 retains button activation through the component.
- R-KB6F9 counts every real clipboard write.
- R-PQ114 preserves the two surfaces’ different press focus.
- R-2ZY9Q retains status semantics.
- R-4QMTF keeps scroll keys on controls.
- R-0Y33Y keeps pane capture working.
- R-8XZ82 preserves attention evidence.
- R-KJ5VF keeps the shared operation consistent.
- R-F64VS respects earlier confirmed decisions.
- R-SMCM7 records the actual decision source.
- R-4DGJ9 reconciles the exception with its detailed rule.
- R-8MRC4 avoids system clocks and sleeps.
- R-F8C4B uses the existing GUI owners.
- R-6A4K7 requests redraw from events or updates.
- R-T7BJX flushes tests outside updates and draws before querying.
- R-VE9DD uses real text for layout-dependent tests.

### Must change

In the fix PR make these narrow additions directly from the settled request. Record the extension alongside the
top-message precedent in `spec-lore/HISTORY.md`.

- In `CONTRACT/keyboard-focus.md` R-6V6DF replace “and reach nothing under the file status line or refused-click
  explanation that the first click put away (R-GJ3JZ).” with “and reach nothing under the file status line or
  refused-click explanation that the first click put away (R-GJ3JZ) or the upload messages it dismissed in a terminal or
  chat (R-EDBS2).”
- In `CONTRACT/attachments.md` R-EDBS2 keep “Dismiss clears the messages without hiding or cancelling an upload in
  progress.” and detail “Dismissing them doesn't cancel or hide an upload in progress.” Add after each “In a terminal or
  chat, later clicks in the same sequence on Dismiss reach nothing the strip uncovered. The next independent click works
  immediately (R-6V6DF).”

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
