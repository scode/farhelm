# Explain the wait after an unanswered container creation request

Build this as one independent draft PR. No prerequisite plan. The maintainer wants separate plans unless the work
touches the same component and functionality.

## Goal and acceptance criteria

- **Explain the wait after an unanswered container creation request.** Document the 15 minutes from the original request
  before repeating it or deleting the entry when no container is found. Tell users when to try Delete again. From plan
  `tests-helm-store`.

## Implementation outline

“Explain the wait after an unanswered container creation request.” Apply R-S1AE1 below. In
`crates/farhelm-helm/src/environment/podman.rs` change only the absent pending container Delete refusal in `destroy`.
Say the container may still be starting, its entry stays in the list for now and to try Delete again once 15 minutes
have passed since Farhelm asked to create the container (not the start of preparation). No countdown reset, automatic
retry or guaranteed success. Keep identity verification, recovery during the wait, missing timestamp safeguards, create
behavior and the existing clock. Keep the repeat-create assertion in `podman/tests.rs`. Add a separate `destroy` refusal
check for an absent pending container, including retry advice, the retained entry and unchanged original timestamp.
Verify the deadline with controlled time or stored timestamps. Follow `review_feedback_queue/AGENTS.md` to narrow
`interrupted-container-work-blocks-retries.md` and its index line only for the resolved Delete case. Preserve the build,
pull and create issues.

Remove only the Plan follow-ups entry quoted above from `TODO.md` in this PR. Run
`python3 -B scripts/todo-picker.py check`.

## Execution

First verify the nearest Git worktree (including a Git file) or jj workspace containing the session belongs to Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing anything, even a log, and report
the checkout error. Never try an enclosing checkout. Resolve project paths from this root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim resolve `plan/container-delete-wait-wording` with
`cargo xtask records path plan/container-delete-wait-wording`. Invoke `agent-resumeable` with the absolute path to its
`log.md`. Start fresh if absent. Otherwise read all of it, compare reality including open PRs, decisions and pushed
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
`plan/container-delete-wait-wording/01-container-wait` for the single draft PR. Restructure corrections into their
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
`farhelm-plan-container-delete-wait-wording-watchdog.json` in the executing checkout's parent, outside the record.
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

- R-RQ73C, R-A0W0N, R-VJVZW, R-A4AXM, R-KWVGX, R-8HYVR, R-S51VJ, R-S6JK2, R-DBW0W and R-HMJBJ keep ownership, cleanup,
  absence evidence and Forget guards.
- R-GVT14, R-5AQEC, R-M94MJ and R-PZCF1 preserve the pending-send write, bound endpoint and identity proof.
- R-HH78C, R-19PR4, R-0Z07M, R-0RC7R, R-DNXMR, R-9W3V3, R-6JWHW, R-9JJ4R, R-3575J and R-A7P8K preserve explicit Delete,
  reply bounds and outcomes.
- R-8HBF7, R-0GR9Q, R-H9ZJQ, R-C2J4H, R-TXBF3, R-VMK55, R-3RFY3, R-0NTQR, R-4WPC7, R-48XTJ and R-7NVTN retain provider
  boundaries and launch and cleanup lifetimes. R-0GZCQ requires actionable failures.
- R-STXSN, R-SMCM7, R-F64VS and R-765KA preserve product authority, confirmed decisions and scoped exceptions.
- R-C01GH, R-45WQF, R-ADKGZ, R-DS5H8, R-F4YP1, R-7EY82 and R-5TXJT preserve cleanup and failed host visibility.
- R-DJVBD, R-1JPG5, R-96JHS, R-STGYN and R-QHKRK preserve endpoint and ownership checks.
- R-6EA17, R-JC44E, R-068V0, R-KZ5JW, R-09A25, R-4NHYT and R-EQYJ5 keep Delete outcomes and displayed failures intact.
- R-J2P84, R-6Y7V6, R-4K56R, R-9EWET and R-6DFVM keep agent answers and failure notices distinct.

### Must change

The adopted request records existing timing without changing a guard. Preserve the confirmed cleanup decision in
`spec-lore/HISTORY.md`.

- R-S1AE1 currently reads “Failed cleanup and interrupted container launches stay discoverable for explicit deletion;
  nothing resumes an interrupted launch at helm startup.” Replace with “Failed cleanup and interrupted container
  launches stay discoverable for explicit deletion. Nothing resumes an interrupted launch at helm startup. If a
  container creation request went unanswered and no container is found, Farhelm waits at least 15 minutes from that
  request before repeating it or deleting its entry.”

In `CONTRACT/environments-containers.md` append to R-S1AE1 detail “An empty lookup during those 15 minutes does not
establish absence. A container found meanwhile can still be recovered. Expiry alone schedules no retry.”

### Concern checks

R-3BX7G and R-6D400 no, neither wire nor version or snapshot changes. R-ZM4W8 no, stored data and defaults retain their
meaning. R-QMPWJ no, no restart, running session or update handoff changes. R-RDJKN and R-C5698 no, no site, bundle,
installer or updater work. No public API or CLI syntax changes. An agent waiting for a launch can see the revised
cleanup reason on stderr when creation and cleanup both fail. Preserve the launch result, escaping and length cap
(R-4K56R in `crates/farhelm-helm/src/agent_requests/CONTRACT.md`, R-6DFVM in `crates/SHARED/agent-relay.md`) and the
retained host without a new launch notice (R-6Y7V6 in `CONTRACT/agent-cli-environments.md`). No new connection,
credential flow, trust decision or destructive action. No new harness or provider branch. The existing wait and deletion
proof in `CONTRACT/environments-containers.md` stay intact.

Run the whole-stack review once under `plans/.agents/executing.md`, “Executing one plan”, step 11, applying
`.agents/spec-compliance-review.md`, “Repeating a review”. Block on unlisted changes needing maintainer approval.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

## Release note

No release note now; ask during the release.
