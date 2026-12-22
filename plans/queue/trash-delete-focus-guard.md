# Eliminate Delayed Trash Focus Jump and Guard Entry Delete Presentation

Keep whichever prior Trash button held focus focusable-while-busy for immediate focus return on cancel/dismiss, and
guard individual entry Delete with ActionFrame.

## Goal

Execute the recorded triage outcome `## trailing-trash-delete-all-cancel-delayed-focus-jump.md` (`fix code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/trash-delete-focus-guard/01-trash-delete-focus-guard`, and draft PR on
`scode/farhelm`.

In `crates/gui/farhelm-gui/src/trash/dialog.rs`, cancelling or dismissing Trash Delete all when prior focus was on an
individual entry's Delete/Retry button or another host's unavailable "Delete all on" button hits `InLayer::Wait`,
leaving focus elsewhere during the 700 ms `SETTLE` pause and then jumping onto an unconfirmed permanent Delete button
with no presentation guard. Split `subject_gone` from `return_focus`, keep the prior focused button `.busy(unavailable)`
until settled so focus returns immediately, and guard individual entry Delete (`Handles::delete`) with a keyed
`ActionFrame`.

### Acceptance criteria

- Read `subject_gone` directly from `self.asked.as_ref().and_then(|a| a.host)` so closing a stale host confirmation
  always tracks the question's actual host (`R-HVZFM`, `R-RDTK2`).
- Replace `asked_by` with `return_focus: Option<WeakFocusHandle>` (set from `prior` in `TrashDialog::ask` and cleared
  once `self.asked.is_none() && self.settled` or when a new question opens so `R-A06TZ`'s empty-body scroll stop is
  preserved).
- Maintain `entry_deletes: HashMap<(i64, String), FocusHandle>` pruned to shown entries (mirroring `host_deletes`), so
  both `host_section` and `entry` use `.busy(unavailable)` when `return_target.as_ref() == Some(&focus)` and
  `.disabled(unavailable)` otherwise.
- Gate `Handles::delete` (entry Delete/Retry) with
  `window.use_keyed_state((ElementId::from(...), "trash-delete"), cx, |_, _| ActionFrame::default())`
  (`prompt::when_shown`) so clearing `.busy` after the **700 ms** `SETTLE` pause (`dialog.rs:89`; keep `SETTLE` at 700
  ms, do NOT shorten to 400 ms) waits for presentation.
- Add deterministic GPUI regression tests in `crates/gui/farhelm-gui/src/trash/dialog/tests.rs` covering immediate focus
  return for entry Delete/Retry and non-asking host Delete-all-on under the macOS click rule
  (`set_click_focuses_controls(false)`), and verifying pre-presentation presses on a newly settled entry Delete/Retry
  are ignored until presented.
- Remove `review_feedback_queue/trailing-trash-delete-all-cancel-delayed-focus-jump.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-trash-delete-all-cancel-delayed-focus-jump.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-trash-delete-all-cancel-delayed-focus-jump.md` (Q12, `fix code`): keep the prior Trash button
  focusable-while-busy for immediate focus return and guard entry Delete with `ActionFrame`.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `CONTRACT/checkouts-trash.md` (`R-SD38R`, `R-HVZFM`, `R-D9SQ8`, `R-RDTK2`, `R-M3446`), `CONTRACT/keyboard-focus.md`
  (`R-DK175`, `R-1AA63`, `R-KR9GC`, `R-A06TZ`), `CONTRACT/helm-connection.md` (`R-G9KB0`, `R-YT23K`),
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-FZ5CF`, `R-MGT79`, `R-8GH0R`).
- Keep `SETTLE` at its existing `700 ms` duration (`dialog.rs:89`).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Per planning review, split `subject_gone` (`self.asked.as_ref().and_then(|a| a.host)`) from
  `return_focus: Option<WeakFocusHandle>` rather than introducing a multi-variant `asked_by` enum that would conflate
  the question's host with the previously focused button and duplicate `Asked.prior`.
- Use `window.use_keyed_state` for entry Delete's `ActionFrame` rather than maintaining a second parallel `HashMap` on
  `TrashDialog`.

## Implementation outline

Refactor `TrashDialog` in `crates/gui/farhelm-gui/src/trash/dialog.rs`: drive `subject_gone` from `self.asked.host`,
track `return_focus: Option<WeakFocusHandle>` cleared once `asked.is_none() && settled`, keep pruned
`entry_deletes: HashMap<(i64, String), FocusHandle>`, switch `host_section` and `entry` to test
`return_target.as_ref() == Some(&focus)` for `.busy(unavailable)` vs `.disabled(unavailable)`, and gate
`Handles::delete` with keyed `ActionFrame`. Update nearby comments citing `R-SD38R`, `R-DK175`, `R-1AA63`, `R-G9KB0`,
`R-TS3VJ`, `R-A06TZ` and add GPUI tests in `trash/dialog/tests.rs`.

### Planned paths

- `crates/gui/farhelm-gui/src/trash/dialog.rs`
- `crates/gui/farhelm-gui/src/trash/dialog/tests.rs`

### Planned PR

1. **`plan/trash-delete-focus-guard/01-trash-delete-focus-guard`** — implements
   `## trailing-trash-delete-all-cancel-delayed-focus-jump.md` (`fix code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted Trash dialog GPUI tests (`trash::dialog::tests`) via `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/trash-delete-focus-guard` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/trash-delete-focus-guard/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-trash-delete-focus-guard-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/trash-delete-focus-guard` record directory). Watch the
executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/trash-delete-focus-guard/01-trash-delete-focus-guard`. Keep the PR a
draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/trash-delete-focus-guard` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/trash-delete-focus-guard`'s `log.md` with a scannable `DECISION`
label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/trash-delete-focus-guard/01-trash-delete-focus-guard` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/trash/dialog.rs
```

### Must honor

- `R-SD38R`, `R-HVZFM`, `R-D9SQ8`, `R-RDTK2`, `R-M3446` (`CONTRACT/checkouts-trash.md`): Immediate focus return to prior
  control on cancel/dismiss; single-entry Delete stays unconfirmed; stale host question still drops cleanly.
- `R-DK175`, `R-1AA63`, `R-KR9GC`, `R-A06TZ`, `R-HHRNV`, `R-W4PPP` (`CONTRACT/keyboard-focus.md`) & `R-KNSJK`, `R-4QMTF`
  (`components/CONTRACT.md`): No delayed post-settle focus jump; empty/all-disabled archive body retains its scroll
  stop.
- `R-G9KB0`, `R-YT23K` (`CONTRACT/helm-connection.md`) & `R-DT3YT`, `R-TS3VJ`, `R-2TZ5M` (`prompt/CONTRACT.md`): Entry
  Delete/Retry acts only on presented frames and keeps the 700 ms `SETTLE` pause.
- `R-TJJMT`, `R-3N7MJ` (`session_list/CONTRACT.md`) & `R-D4W55` (`session_list/INTERNALS.md`): Removing rows offer no
  second action; host incarnation and connection checks hold.
- `R-J71VR`, `R-FZ5CF`, `R-MGT79`, `R-8GH0R` (`focus/CONTRACT.md`): Focus moves stay inside `focus::focus_in_layer` with
  no `window.defer`.

### Must change

None.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (hardens permanent checkout-trash deletion focus return
  and presentation gating; opened `CONTRACT/checkouts-trash.md`, `CONTRACT/keyboard-focus.md`,
  `CONTRACT/helm-connection.md`, `CONTRACT/destructive-consent.md`); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
