# Say which folders Checkout Trash can permanently delete

Build this as one independent draft PR. No prerequisite plan. The maintainer wants separate plans unless the work
touches the same component and functionality.

## Goal and acceptance criteria

- **Say which folders Checkout Trash can permanently delete.** In per-host and all-host Delete all confirmations, make
  the button help and both explanations agree on singular and plural counts, separate checked and unchecked entries and
  explain what can remain on disk. From plan `tests-gui-hosts-and-settings`.

## Implementation outline

GUI source paths in this outline are relative to `crates/gui/farhelm-gui/src/`.

“Say which folders Checkout Trash can permanently delete.” For both per-host and all-host Delete all, use frozen batch
counts in `trash/listing.rs` and `trash/dialog.rs` for both explanation sentences and the hover and accessible help of
**Delete permanently**. Keep that label. Count checked and unchecked groups separately, including one of each. Use
singular or count-neutral wording. For unchecked-only and mixed batches explain that only verified folders can be
deleted and an unchecked entry can be forgotten while its folder remains on disk. Preserve the permanent loss warning
for uncommitted or unpushed work, hosts, sizes, focus, scope, checks and actual deletion behavior. Exercise the count
combinations and both scopes in listing and dialog tests including the button description. Leave single-row actions and
partial-deletion races alone.

Remove only the Plan follow-ups entry quoted above from `TODO.md` in this PR. Run
`python3 -B scripts/todo-picker.py check`.

## Execution

First verify the nearest Git worktree (including a Git file) or jj workspace containing the session belongs to Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing anything, even a log, and report
the checkout error. Never try an enclosing checkout. Resolve project paths from this root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim resolve `plan/trash-delete-confirmation-wording` with
`cargo xtask records path plan/trash-delete-confirmation-wording`. Invoke `agent-resumeable` with the absolute path to
its `log.md`. Start fresh if absent. Otherwise read all of it, compare reality including open PRs, decisions and pushed
commits, and resume after step 7's independent check. Follow `plans/.agents/outside-files.md` for settings, notes and
record pushes.

Immediately after the resume protocol, before delegation, run the resource watchdog as specified below. Explicit
no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Consider parallel work only at your own model and effort, in separate workspaces for concurrent
writers. You own integration. Never delegate implementation to a weaker model or lower effort. Use native agents or
`scode-harness-shellout` where unavailable. The mandated PR gate and the resume check, blocked question and report cold
reads, spec compliance and final wording reviews in `plans/AGENTS.md`, “Sub-agents this file requires”, keep their
prescribed settings.

Use `jjstack` from step 6's `main@origin` base or resume your own open stack with the required careful rebase. Never
base on another plan or rebase onto main mid-run or before delivery. Use
`plan/trash-delete-confirmation-wording/01-trash-consent` for the single draft PR. Restructure corrections into their
owning PR, including on resume. Before each push verify the claim and push records per step 9. Never mark ready, merge
or edit `plans/`. Use only the queue script for state. Leave docs pages and screenshot scripts alone. Follow root
AGENTS.md for Conventional Commits, Changelog fragments and Tests and validation. Apply path instructions, documentation
pass, test authoring and evidence rules per PR. Use recorded focused tests, the Rust sleep check for test edits and
structural and format checks as applicable. Check the final diff for gaps.

## Review and completion

Before finishing each PR require one fresh-context **Opus high** reviewer. Give it the checkout root resolved at
runtime, PR range or bookmark, goal and acceptance criteria, a private output file and this charter. Include
`.agents/test-authoring.md` verbatim for test changes. Review correctness, bugs, missed cases, invariants, fit to the
goal, design, simpler alternatives and idiomatic code. Write findings in severity order with file, quoted code, problem
and smallest fix. Change nothing else and touch no VCS state. Resolve findings before moving on.

Before a substantial departure or another repair round on a repeatedly corrected component, give a fresh reader at your
own model and effort the request, settled decisions, outline, diff, departure, why needed and simpler alternative ruled
out. Use this charter.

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

Give delegates bounded work. Have them report unapproved mechanisms, dependencies, checks and incomplete work before
building beyond scope. Remove unnecessary machinery. Decide routine forks including close reuse calls within scope and
record major decisions and alternatives as DECISION. Never ask questions in conversation or offer optional extras. Put
information and possible follow-ups in the report. For a material expansion, weaker guarantee, omission or required
authorization without a settled fallback, finish independent work and block under step 10. A review or log cannot
authorize it. Honor later Decisions over this text and drop superseded work and checks.

Done means the draft PR exists, passes its gate and meets the goal and latest Decisions. Delivery and close follow steps
11–12 separately, including the final wording review and report cold read.

## Resource watchdog

Resolve the scode-build-goal skill's `scripts/watchdog` with realpath. Keep
`farhelm-plan-trash-delete-confirmation-wording-watchdog.json` in the executing checkout's parent, outside the record.
Follow the skill's “Resource watchdog” instructions throughout. Record handles, mechanism, status and watched paths in
the log and handoffs. Reconcile earlier fresh samplers through recorded handles or verified owned status PID before
starting your own. Ignore unrelated callbacks. Verify each session on separate throwaway status files at five seconds
with synthetic alert, killed sampler and observer-first stall after two samples (STALE within two missed intervals).
Stop throwaways.

Run observe before sample, both with `--status`, using Claude Code's paired 30-minute Monitors (rearm together) or
Codex's skillette-codex-wake-on-exit with `--exit-on-event` on observe. Rearm on events and replace stalled samplers
after stopping them and checking output. Without working callbacks including noninteractive runs log the fallback and
run sample in the background. Sample every 60 seconds with a separate `--path` for checkout, home, system temporary
directory, status parent, session scratch and later build or worktree filesystems (restart to add). Keep default
filesystem and memory limits. Run check at startup, before launches, after events and at boundaries. Pause launches on
shortage, missing Deno or monitoring failure. Reclaim only owned expendable resources, pause offending work, restore
monitoring and require a passing check. Log persistent failures as blockers. Never poll or extend the interval. Stop
owned monitors at close.

## Spec compliance

### Must honor

- R-MSEN9, R-HXPNJ, R-2SRFP, R-C8Q6V and R-CYFE7 keep consent scoped to the presented question. Never skip Trash
  confirmation.
- R-ADFJ2, R-DNR1S, R-3Q9K1, R-HYK37, R-D4W55, R-TJJMT, R-61PDF, R-ERKQK, R-Y8BEK and R-HVZFM preserve counts,
  exclusions, partial sizes, frozen IDs, independent dispatch, lost replies and single-row behavior.
- R-3GKXF, R-RXSFZ, R-P2QSB, R-W8JGC and R-CEGA0 preserve identity checks, folder protections and the distinction
  between discarding an entry and deleting its folder.
- R-YNKQ8, R-SD38R, R-4PAGG, R-R6TZG, R-AMCX3, R-45WFZ and R-930QX preserve focus, placement and answer guards.
- R-4J7VJ, R-7WYCK, R-07RYQ, R-ZTSHZ, R-NJES0, R-AVV1M, R-VVCRW, R-AXZPT, R-95RYK and R-KJ5VF preserve readable,
  accessible help, escaped host names and consistent warnings. Keep the verification caveat visible within the help
  limits.
- R-T2TN6, R-4K6V3, R-HSMRA, R-T7BJX, R-N05K3 and R-RQX27 keep GUI checks deterministic and on production paths.
- R-STXSN, R-SMCM7, R-F64VS and R-765KA preserve product authority, confirmed decisions and scoped exceptions.
- R-G9KB0, R-QVWQ1, R-P28Q5, R-SGBA8 and R-569FE preserve Trash terminology, scope and safeguards.
- R-2JEE1, R-4F46F, R-N9C6S, R-7KPFS and R-TRNS6 keep focus and help accessible.
- R-8MRC4, R-G645K and R-VE9DD preserve GUI scheduling, callback safety and checks on real text.

### Must change

None. Both descriptions must reflect the existing verification and consent rules.

### Concern checks

R-3BX7G and R-6D400 no, neither wire nor version or snapshot changes. R-ZM4W8 no, stored data and defaults retain their
meaning. R-QMPWJ no, no restart, running session or update handoff changes. R-RDJKN and R-C5698 no, no site, bundle,
installer or updater work. No public API, agent CLI or terminal change. No new connection, credential flow, trust
decision or destructive action. No new harness or provider branch. Existing consent wording touches
`CONTRACT/destructive-consent.md` and `CONTRACT/checkouts-trash.md` without changing authorization.

Run the whole-stack review once under `plans/.agents/executing.md`, “Executing one plan”, step 11, applying
`.agents/spec-compliance-review.md`, “Repeating a review”. Block on unlisted changes needing maintainer approval.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

## Release note

No release note now; ask during the release.
