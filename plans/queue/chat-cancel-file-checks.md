# Cancel a chat file check when leaving the agent view

Build this as one independent draft PR. No prerequisite plan. The maintainer wants separate plans unless the work
touches the same component and functionality. The specific request was “Do the follow-up about switching away from the
agents view”.

## Goal and acceptance criteria

- **Cancel a chat file check when leaving the agent view.** Switching to a shell tab must cancel the pending hover check
  without waiting for another chat frame. Keep downloads and copies the user started running. From plan
  `terminal-scrolls-and-draws`.

## Implementation outline

“Cancel a chat file check when leaving the agent view.” In `crates/gui/farhelm-gui/src/direct_agent/links.rs` have
`TranscriptLinks::hidden` withdraw the pending host file hover through the existing tracking path as soon as the
transcript is hidden. A hidden view may never paint again. Match terminal tab cleanup. Account for a deferred start
already queued when hiding. A host may finish an old request, but its answer must never affect a new hover. Do not
cancel a download or copy the user started. Exercise tab hiding with a held reply, without another chat paint, and a
fresh hover in `crates/gui/farhelm-gui/src/direct_agent/tests.rs`. Check transfer independence. Keep tunnel behavior
intact.

Remove only the Plan follow-ups entry quoted above from `TODO.md` in this PR. Run
`python3 -B scripts/todo-picker.py check`.

## Execution

First verify the nearest Git worktree (including a Git file) or jj workspace containing the session belongs to Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing anything, even a log, and report
the checkout error. Never try an enclosing checkout. Resolve project paths from this root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim resolve `plan/chat-cancel-file-checks` with `cargo xtask records path plan/chat-cancel-file-checks`. Invoke
`agent-resumeable` with the absolute path to its `log.md`. Start fresh if absent. Otherwise read all of it, compare
reality including open PRs, decisions and pushed commits, and resume after step 7's independent check. Follow
`plans/.agents/outside-files.md` for settings, notes and record pushes.

Immediately after the resume protocol, before delegation, run the resource watchdog as specified below. Explicit
no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Consider parallel work only at your own model and effort, in separate workspaces for concurrent
writers. You own integration. Never delegate implementation to a weaker model or lower effort. Use native agents or
`scode-harness-shellout` where unavailable. The mandated PR gate and the resume check, blocked question and report cold
reads, spec compliance and final wording reviews in `plans/AGENTS.md`, “Sub-agents this file requires”, keep their
prescribed settings.

Use `jjstack` from step 6's `main@origin` base or resume your own open stack with the required careful rebase. Never
base on another plan or rebase onto main mid-run or before delivery. Use `plan/chat-cancel-file-checks/01-chat-hover`
for the single draft PR. Restructure corrections into their owning PR, including on resume. Before each push verify the
claim and push records per step 9. Never mark ready, merge or edit `plans/`. Use only the queue script for state. Leave
docs pages and screenshot scripts alone. Follow root AGENTS.md for Conventional Commits, Changelog fragments and Tests
and validation. Apply path instructions, documentation pass, test authoring and evidence rules per PR. Use recorded
focused tests, the Rust sleep check for test edits and structural and format checks as applicable. Check the final diff
for gaps.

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
`farhelm-plan-chat-cancel-file-checks-watchdog.json` in the executing checkout's parent, outside the record. Follow the
skill's “Resource watchdog” instructions throughout. Record handles, mechanism, status and watched paths in the log and
handoffs. Reconcile earlier fresh samplers through recorded handles or verified owned status PID before starting your
own. Ignore unrelated callbacks. Verify each session on separate throwaway status files at five seconds with synthetic
alert, killed sampler and observer-first stall after two samples (STALE within two missed intervals). Stop throwaways.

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

- R-HDDB6, R-F53V8, R-M5XPE, R-FAJVX, R-NFHM0, R-99F5K, R-8CCXS keep hover freshness, disclosure, press, hold and tunnel
  checks.
- R-CZFGC, R-9XT34, R-NY7J3, R-1JGRX, R-XH6XQ, R-N7S0F, R-6WGM2, R-3RJ9Q preserve transfers while hidden and the
  existing disposal and clipboard supersession rules.
- R-BN1BE, R-6HJWY, R-1ZM6T, R-1ASHS keep saves in the download store and copies with their owner. R-PKRA3 and R-2B4KQ
  protect disclosures.
- R-T2TN6, R-4K6V3, R-HSMRA, R-T7BJX, R-N05K3 and R-RQX27 keep GUI checks deterministic and on production paths.
- R-STXSN, R-SMCM7, R-F64VS and R-765KA preserve product authority, confirmed decisions and scoped exceptions.
- R-Z6HX9, R-TS3VJ, R-47Y29, R-6NG78 and R-GJ3JZ keep chat's terminal link gestures and disclosure guards.
- R-GB343, R-SXBM3, R-KB6F9 and R-TS3PM preserve the hidden view, stream and transfer ownership.
- R-APDH7, R-EKDXV, R-PAHYP, R-6D2GZ and R-TN67E keep file checks independent of transfers.
- R-1CA9Z, R-8MRC4, R-6A4K7, R-S6GA7, R-0GZCQ and R-KJ5VF keep scheduling, redraws and failure handling consistent.

### Must change

None. Hiding a chat already ends the hover under R-HDDB6.

### Concern checks

R-3BX7G and R-6D400 no, neither wire nor version or snapshot changes. R-ZM4W8 no, stored data and defaults retain their
meaning. R-QMPWJ no, no restart, running session or update handoff changes. R-RDJKN and R-C5698 no, no site, bundle,
installer or updater work. No public API, agent CLI or terminal change. No new connection, credential flow, trust
decision or destructive action. No new harness or provider branch. Only the view’s transient hover changes.

Run the whole-stack review once under `plans/.agents/executing.md`, “Executing one plan”, step 11, applying
`.agents/spec-compliance-review.md`, “Repeating a review”. Block on unlisted changes needing maintainer approval.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

## Release note

No release note now; ask during the release.
