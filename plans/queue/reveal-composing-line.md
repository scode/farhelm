# Keep the active composition line visible in growing text boxes

## Settled request

- **Keep the active composition line visible in growing text boxes.** Scroll the surrounding form minimally on
  input-method composition, revision and cancellation as on edits. Allow manual scrolling between edits. Leave
  cursor-only navigation alone. From plan `question-box-scroll-cursor`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/components/text_input.rs`, observe displayed composition transitions in focused Area and
Composer fields even without an owner subscription. A committed-value comparison misses cancellation, and equal-length
replacements can wrap differently. Reuse the existing observation pattern and one-shot pending flag independently of
committed edits, undo, paste and owner events. Reset transient state on blur or programmatic replacement.

Keep the render and deferred focus checks, selection-end measurement, clamping and fallback in `Field::reveal_edit`.
Coalesce with escaped-copy requests in `direct_agent/view/question_dock.rs`. Preserve that path for one-line fields and
keep first-draw focus separate. No per-form scroll logic or Kit changes.

Use with_real_text_system and components/tests/dialog.rs open_growing_field (no owner subscription), draft_bounds and
the existing wheel-over-padding setup. In direct_agent/tests/questions.rs reuse answer_at_edge and check_answer_end.
Start plain visible marked text that wraps, revise across a wrap and cancel before commit. Verify the focused selection
line ends just inside the appropriate edge, with enough content below to rule out passive clamping. Wheel away between
edits, redraw and move only the caret without snapping back. Ensure the next actual revision reveals again, even at
unchanged byte length. Cover compose_for_test(Some("")) and the component helper cancel_composition_for_test for Linux.
None commits. Retain the existing escaped answer/date, row cap, ordinary edit and programmatic replacement cases. No new
screenshots or changes to in-app wording needed.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If it isn't, stop before writing anything, including a log.
Never fall back to an enclosing checkout. All repository paths start at the root of the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/reveal-composing-line` record with `cargo xtask records path plan/reveal-composing-line` and invoke
`agent-resumeable` on its resolved `log.md`. A missing log means a fresh start. Otherwise read it all, reconcile with
the current claim, Decisions, bookmarks and open PRs, and resume under steps 5–7. Keep handoff material in the record's
`notes/`. Follow `plans/.agents/outside-files.md` for settings and pushes.

Immediately after log setup, before delegation, follow the full resource watchdog protocol in `scode-build-goal`, “What
the goal file must contain”. Resolve its bundled `scripts/watchdog` with realpath. Put
`farhelm-plan-reveal-composing-line-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile and stop any surviving sampler for this plan before starting your own. Verify alert, exit and stale
delivery with throwaway five-second runs. Arm observer before sampler using the skill's harness procedure or logged
background fallback. Sample every 60 seconds at default thresholds, covering checkout, home, system temporary directory,
status directory, session workspace for temporary files and any new worktree or build filesystem. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before launches, on resume and at boundaries. Pause
launches on shortages or monitoring failure until corrected and checked, log unresolved blockers and stop owned monitors
at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate implementation or investigation to a weaker model or lower effort. Consider
bounded same-model, same-effort parallel work in isolated checkouts when useful. Integrate it yourself. The resume
check, cold reads of a block and report, spec-compliance review and final user-facing text review in `plans/AGENTS.md`,
“Sub-agents this file requires”, are exempt and keep their prescribed settings. Use `scode-harness-shellout` for
required models unavailable natively.

### Scope and decisions

Before a substantial departure or another round of repeated repairs, get a fresh-context review at your own model and
effort. Reuse an appropriate checkpoint. Give the reviewer the request, decisions, outline, constraints, relevant paths,
diff, proposed departure, why it's needed, simpler option ruled out and a private findings file. Use this charter.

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

Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and gaps. Remove unnecessary machinery.
Log consequential choices and alternatives as DECISION. Never ask in conversation, even for optional work. Decide
routine forks within scope. For an uncovered approval, expanded scope, weaker guarantee or omitted requirement, finish
independent work and block under step 10. A review or log entry grants no authority. Apply any later scope reduction to
code and checks. Put useful context and possible follow-ups in the report.

### Draft PRs and review

Use `jjstack` for a linear stack of small draft PRs on step 6's `main@origin` base or this plan's own resumed stack.
Never build on another plan or rebase mid-run or before delivery. Use `plan/reveal-composing-line/<nn>-<short-name>`.
Restructure the owning PR, including earlier runs, instead of stacking corrections. Apply step 9 before each push. Never
mark ready or merge. Only the queue script changes plan state. Leave `plans/`, docs pages and screenshot specs
untouched.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”, including targeted
regression checks and a final assessment of the combined diff. Remove the covered `TODO.md` entry in the last code PR.
Remove any open `review_feedback_queue/` item explicitly fixed in its fixing PR following that queue's rules.

Before finishing each PR require one fresh-context **Opus high** reviewer, with no author conversation. Supply checkout
root, range or bookmark, acceptance criteria, a private findings filename and the full test checklist for test changes.
Review general correctness, bugs, missed cases, invariants, goal compliance, design fit, simpler alternatives and
language idioms. Write findings only to that file, most severe first, with path, quoted code, defect and smallest fix.
Change nothing else, including VCS state. Address findings before moving on.

Done means the open draft stack passes every PR gate and meets the acceptance criteria and latest `## Decisions`, which
control on conflict. Finish reviews and deliver the report under step 11, then close under step 12.

## Spec compliance

Run `scripts/spec-for` on the actual paths and affected parts before editing. Check history, routing, consumers and
enforcement, and run `python3 -B scripts/spec-for check`. Apply every listed edit with the code it governs, keeping
summaries and details consistent. These routine changes follow directly from the settled request. No separate approval
is implied.

### Must honor

- R-3ZXYP, R-RQADB, R-SDZDW, R-4XB1H. Last-drawn bounds, drawn targets only, least vertical distance with margin, inner
  regions first, account for intervening scroll. Redraw only for changed offsets. Preserve focus-move behavior.
- R-1AA63, R-RBT5F, R-9K1CK, R-W4PPP, R-4QMTF, R-8AQQD. Leave focus, typing, composition guards and keyboard scrolling
  alone.
- R-YC4WY, R-7Q1B1. Preserve escaped answer above raw field, independent form scrolling, controls, keyboard reach and
  explicit submission.
- R-1CA9Z, R-F8C4B, R-BN6N3, R-SEXFD, R-N5DRS. Reuse component and focus owners, keep Kit confined and pinned.
- R-6A4K7, R-T2TN6, R-VE9DD, R-T7BJX. Defer outside prepaint. Use automated real-text tests, flush effects outside
  window updates and draw before measuring.
- R-MGT79, R-J71VR, R-8GH0R, R-0M22M — Defer only scrolling, respect focus ownership and keep child updates independent.
- R-54J4H, R-Y35VV, R-VDCN9, R-P8XKC, R-N40W8 — Preserve composition, action and form key guards.
- R-3K9DF, R-67S0N, R-TVR0D — Retain escaped disclosures alongside raw edits.

### Must change

In crates/gui/farhelm-gui/src/components/CONTRACT.md, R-D4YBF, update the summary and the first detail paragraph
together. Leave the bounds paragraph intact. Add the new regressions to enforced_by. Routine extension covered by the
TODO.

Current summary

> Only user edits in a focused `TextInput`, including composition changes to an escaped copy, trigger its one-shot
> deferred reveal in enclosing `focus::scroll_region`s. Show the caret line in a growing box (bounds and fallback in
> detail), the whole field otherwise. Leave focus and subsequent manual scrolling alone.

Proposed summary

> Only user edits in a focused `TextInput` trigger its one-shot deferred reveal in enclosing `focus::scroll_region`s.
> Starting, revising or cancelling composition counts in a growing box and whenever it changes an escaped copy. Show the
> caret line in a growing box (bounds and fallback in detail), the whole field otherwise. Leave focus and subsequent
> manual scrolling alone.

Current detail

> Inside a `focus::scroll_region`, a focused `TextInput` defers one reveal with `window.defer` from the render after a
> user edit. That way the bounds include any wrapping, even of an escaped copy above the field (R-YC4WY). An input
> method changing that copy during composition counts too. The reveal moves no focus and leaves subsequent manual
> scrolling alone. A pointer press, moving the caret alone, programmatic `set_text`, idle redraws and timer ticks never
> trigger it.

Proposed detail

> Inside a `focus::scroll_region`, a focused `TextInput` defers one reveal with `window.defer` from the render after a
> user edit. That way the bounds include any wrapping, even of an escaped copy above the field (R-YC4WY). Starting,
> revising or cancelling composition counts in a growing box even without an escaped copy or a committed edit. In any
> field, changing the escaped copy during composition or on cancellation counts too. The reveal moves no focus and
> leaves subsequent manual scrolling alone. A pointer press, moving the caret alone, programmatic `set_text`, idle
> redraws and timer ticks never trigger it.

### Concern checks

R-3BX7G and R-6D400 — No change to supervisor or host wire formats, snapshots or negotiation. R-ZM4W8 and R-QMPWJ — No
change to persisted data, defaults, restart survival or requirements on older sessions. R-RDJKN and R-C5698 — No change
to release services, installer or updater layout, uninstall reads or the Mac bundle. No new connection, credentials,
trust decision, destructive action or branch outside the harness and provider maps. No change to the taught agent CLI or
terminal content.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted rule change needing the
maintainer. Verified local wording and spec corrections do not restart ordinary review, scope reassessment or unaffected
runtime checks.

## Release note

No release note now; ask during the release.
