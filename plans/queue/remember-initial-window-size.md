# Remember maximizing immediately on first launch

## Settled request

- **Remember maximizing immediately on first launch.** Seed the ordinary frame from the opening size or the safe default
  if already maximized. Preserve the one-second animation delay and restore maximized on subsequent launches under
  R-PQG7D. From plan `rules-hosts-and-app`.

## Implementation and acceptance

Keep the fix in `FrameKeeper` in `crates/farhelm-desktop/src/window_state.rs`. On a missing record, placement still
returns None. The synchronous opening observation from `follow_frame` is the chance to seed an ordinary frame in memory
via `current_normal` before a zoom replaces the pending report. Retain the safe fallback based on the initial size
supplied to placement for an already maximized opening. Never seed from maximized or fullscreen geometry. Preserve
restore confirmation and existing fullscreen handling. Apply the clarification below in this PR.

Use the existing keeper, disk and reload helpers. With no record, observe opening, intermediate zoom sizes and
maximization without a flush between reports. Check no early write, then flush and reopen maximized with the opening
rectangle behind it. Repeat with a maximized first observation and expect the safe ordinary size. Exercise quit before
the timer, a settled ordinary resize, display fit, untrusted positions and restored maximization. Keep the existing
writer and one-second delay.

## Execution

First verify that the nearest Git worktree or jj workspace containing this session (including a Git worktree file) is
Farhelm, with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If wrong, stop without writing anything or trying
a parent checkout. Report the checkout mismatch. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/remember-initial-window-size` with `cargo xtask records path plan/remember-initial-window-size` and invoke
`agent-resumeable` on the resulting absolute path to `log.md`. Start fresh only if absent. Otherwise read it all and
reconcile with the current Decisions, VCS and open PRs per steps 5–7. Keep handoff material in the record's `notes/`.
Follow `plans/.agents/outside-files.md`, "When records are pushed".

Immediately after resume setup and before delegating, start your own resource watchdog. Follow `scode-build-goal`, "What
the goal file must contain", Resource watchdog, in full. Resolve the skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-remember-initial-window-size-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile prior monitors from the log. Verify alert, exit and stale delivery on throwaway files at five seconds.
Arm the observer before the sampler (Codex wake-on-exit or Claude Code Monitors, logged background fallback for
unavailable or failed delivery). Sample every 60 seconds at default thresholds. Watch checkout, home, system temporary
directory, status directory, session scratch and additional worktree or build filesystems. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before every launch and at boundaries. Pause launches on
shortages or failed monitoring until recovered and checked, reclaiming only owned resources. Log persistent blockers.
Stop owned monitors at close.

No-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider bounded same-model, same-effort
help if faster at equal quality, using separate workspaces for writers. Integrate their work yourself. Delegates leave
new mechanisms outside the outline unbuilt and report dependencies, checks and unfinished work. Reviews retain their
required models. Exempt the resume check, question and report cold reads, spec-compliance and applicable user-facing
text reviews under `plans/AGENTS.md`, "Sub-agents this file requires". Use native agents or `scode-harness-shellout`
when the required model is unavailable natively.

### Scope reassessment

Before a substantial departure or another round of repeated repairs, have a fresh reader at your own model and effort
reassess necessity. Reuse a suitable checkpoint. Supply the request, decisions, constraints, existing paths, outline,
diff, proposed departure, why it is needed and simpler alternative ruled out. Give this charter.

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

Never ask the maintainer in conversation, even to offer extra work. Decide routine forks, including in-scope reuse
choices after reassessment, and log consequential choices and alternatives as DECISION. Drop needless machinery. For
scope expansion, weaker guarantees or omitted requirements without a settled fallback, continue independent work and
block under step 10. Neither review nor logging grants permission. Apply later scope reductions to code and checks. Put
caveats and follow-ups in the report.

### Draft PR and review

Aim for one small PR. Own a linear `jjstack` stack on `main@origin` or resume only this plan's open PRs per step 6. Stay
on that base through delivery. Use `plan/remember-initial-window-size/<nn>-<short-name>`. Restructure even earlier runs'
PRs to fold corrections into their owners. Verify the claim with `queue status` and push records before every bookmark
push per step 9. Keep PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Supply
`.agents/test-authoring.md` verbatim to the reviewer for test changes. Leave `plans/`, `website/src/content/docs/` and
`scripts/docs-shots/` alone. Use the queue script for state. Remove the covered `TODO.md` entry in the last code PR. For
any open feedback item fixed, follow `review_feedback_queue/AGENTS.md` and remove its file and index entry in the fixing
PR.

Require one fresh-context **Opus high** review per PR before finishing it. Give the reviewer no author conversation.
Supply the executing checkout root, range or bookmark, goal and a private findings file. Review for correctness, bugs,
unhandled cases, broken invariants, acceptance criteria, design fit, simpler solutions and idiomatic code. Write
findings only to that file, most severe first, with file, quoted code, problem and smallest fix. Change no source or VCS
state. Resolve findings before moving on.

Done when every PR exists as an open draft, passes its gate and together they meet the goal and latest `## Decisions`,
which override conflicting instructions here. Delivery and close follow under steps 11–12.

## Spec compliance

### Must honor

- R-PQG7D and R-81K6B restore maximization over a usable frame.
- R-YS429, R-R7VWC, R-CXWY8 and R-19MF7 preserve ownership, default placement and display checks.
- R-BPZK4, R-3P5K0 and R-4DY53 preserve origin and size rules.
- R-6M63Z, R-M9CM3 and R-63YFC keep fullscreen out of the record and guard restore.
- R-TFCB6, R-YG515 and R-RHD38 preserve encoding and failure handling.
- R-A373P, R-EFNDQ, R-HVJ4R, R-K703W and R-ZD3T1 keep the minimum, testability and bootstrap precedence.
- R-2CQ24, R-WP6AH and R-CC2S1 keep saves private, local and immediate on quit.
- R-FZ8NX, R-7J8AC, R-W79B6, R-0GZCQ and R-765KA preserve compatibility and warn-only failure handling.
- R-STXSN, R-F64VS, R-5HAG9 and R-PYF94 retain the smaller-display decision and desktop code boundaries.

### Must change

The TODO directly settles this clarification to R-345Y1 in `crates/farhelm-desktop/INTERNALS.md`. Keep the animation
detail and enforcement.

Current summary

> Only the report the window settles on counts; it is written through a private sibling file and rename once the window
> has stayed unchanged for a second, and the quit handler writes anything still pending.

Proposed summary

> On first launch keep the opening ordinary frame, or the safe default if already maximized, behind an immediate
> maximize. Save only the latest report after a second unchanged or on quit, whichever comes first. Write pending
> changes through a private sibling file and rename.

### Concern checks

R-ZM4W8 is yes. Read `CONTRACT/desktop-chrome-and-ui.md`, `crates/farhelm-desktop/CONTRACT.md` and its INTERNALS. Also
read the CONTRACTs of `crates/farhelm-helm/src/store` and `crates/farhelm-supervisor/src/store`,
`CONTRACT/durability-and-upgrades.md` and `CONTRACT/settings-and-preferences.md`. An immediate maximize now survives
desktop restart. The v3 format, defaults, field meanings and compatibility fixtures stay unchanged. R-3BX7G and R-6D400
are no. No component wire, stored launch or running host handoff changes. R-QMPWJ is no. Existing sessions and resumed
conversations need nothing new after upgrade. R-RDJKN and R-C5698 are no. Release site, feedback endpoint, installer,
updater and Mac bundle stay unchanged. No agent CLI or terminal output changes, new connections, credentials, trust
decisions, destructive actions or harness or provider branches.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, "Executing one plan", step 11, from
the step-6 base to tip. Apply `.agents/spec-compliance-review.md`, "Repeating a review", to all subsequent edits.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks. An unlisted rule change needing the maintainer without a covering decision blocks at step 10. Follow step 11 for
any final wording review.

## Release note

No release note now; ask during the release.
