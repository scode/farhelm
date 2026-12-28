# Explain what holds up Delete

## Goal and settled decisions

A hidden tab can hold up Delete even after its shell exited. Keep the refusal and every safeguard. Only correct what
Farhelm says about it and about a helper that won't take connections.

The maintainer adopted all confident recommendations in
`product-council/decisions/2026-12-27-frozen-tab-refusals-review.md`. Say when cleanup is uncertain even though the
shell exited. When a helper won't take connections, distinguish it from the agent or shell it runs. Leave Close, process
checks, retries and consent alone.

## Implementation outline and acceptance

Aim for one supervisor PR with focused tests. Under `crates/farhelm-supervisor/src`, follow `SessionHosts::untold` in
`service/session_hosts.rs` and its callers through the final refusal, including the hidden placeholder and held tab
paths. Use the same tab's existing confirmed exit evidence (check `shell_reaped` and `child_exit` at the point of use).
When it remains valid after failed cleanup and a freeze, say the shell exited and Farhelm can't confirm cleanup
finished. A disappeared tab, generic cleanup failure or stale record alone doesn't prove exit. Fresh evidence of a
running shell takes precedence. Keep uncertainty if evidence is lost, including across supervisor restart. Preserve
which blocker wins, what to do next, and when consent is required.

Trace `unreadable_agent_host` back to `Unavailable::NotAccepting` in `hosts/client.rs` and check its shared terminal and
agent uses. A socket name alone identifies a candidate. Say the helper appears to be running when that's all the
evidence shows. Don't imply verified ownership, present liveness from a cached observation, or proof that the child
runs. Check the separate `tab_problem` wording too. Reuse the common reason where accurate and let the caller supply
child context. Never infer helper liveness from a timeout or generic connection failure. Leave unrelated recovery,
technical diagnostics and startup failures alone. No new probes, saved history, retry behavior, protocol, signalling,
consent or deletion changes.

Exercise the actual refusal after a known exit, failed cleanup and unavailable helper, and contrast with lost evidence,
a live shell, and a helper with unknown child state. Check assembled messages and unchanged refusal kinds and safeguards
with focused supervisor tests. Validate affected callers and finish with the plan's whole-stack spec and user-facing
text reviews.

Start with the existing placeholder and consent tests in `service/session_hosts.rs` and
`service/core/tests/host_terminals.rs`. A hidden tab can be awaiting cleanup for reasons other than a verified exit.
Include a competing live tab and check that the message still describes the winning blocker. Keep the ordinary and
environment recovery advice with the caller that already supplies it. Leave the content of the shared Delete advice to
the separate conversation recovery work.

## Running the goal

First confirm the nearest Git worktree or jj workspace containing the working directory (a .git file counts) has a
remote for github.com/scode/farhelm. If it doesn't, stop without writing anything, including the log. Report that this
needs a Farhelm checkout. Never fall back to an enclosing checkout. Paths below are relative to that checkout.

Immediately use agent-resumeable on the absolute log.md path in the directory from
`cargo xtask records path plan/delete-refusal-messages`. If it exists, read it all and reconcile it with the working
copy, pushed PRs and latest Decisions before resuming. Otherwise start fresh. Follow `plans/.agents/executing.md`,
"Executing one plan", including the resume check, the slot's worker settings, the fixed step 6 base, claim and records
checks before each push, and the block and delivery procedures. The latest applicable Decisions win.

### Resources

Start the scode-build-goal resource watchdog after the resume protocol and before delegating. Use realpath on
scripts/watchdog beside that skill and follow its Resource watchdog instructions. Keep
farhelm-plan-delete-refusal-messages-watchdog.json in the checkout's parent. Record paths, handles, delivery mechanism
and state in the log and handoffs. Reconcile any prior monitors first. Stop owned runs through their handles, or the
prior sampler by its recorded pid after verifying identity if the handles no longer work. Always start your own.

Sample every 60 seconds with a --path each for checkout root, home, system temp, status directory and scratch. Restart
with any worktree or build on another filesystem added. Use the default alerts (under 5 GiB free, a quarter for disks
under 20 GiB, or below both 10% and 20 GiB, and memory including cgroup below both 10% and 4 GiB). Shortages repeat
after each further quarter lost and report recovery.

Prove delivery each session with fresh scratch status files at --interval 5. Check --synthetic-alert, exit by killing
the throwaway sampler via its recorded pid and STALE with --stall-after 2 within two intervals of the missed sample. Arm
the observer first. Stop throwaways. In Claude Code use paired 30-minute Monitors for observe then sample, both with
--status. Treat each line as a notification. Rearm both on expiry, observer first, then check. In interactive Codex use
skillette-codex-wake-on-exit separately for observe --exit-on-event then sample. Callbacks arrive at turn ends.
Acknowledge only owned runs, rearm the observer on exit 10, and for STALE stop the sampler via wake-on-exit stop,
inspect its stdout for alerts and replace it. Run check after arming.

If neither works or verification fails, log it and use a background sampler with boundary checks. Never poll on a timer.
Run check --status before each workload launch, on resume and at natural boundaries. For ALERT or WORSE pause launches,
free owned gated worktrees and caches, wait for or stop the responsible delegate and resume only on a passing check. For
STALE, ERROR, unexpected exit or failed health check pause launches, stop any hung sampler before replacing it, restore
monitoring and check again. Log persistent problems as blockers. Don't retry a second immediate failure before the next
boundary. Missing Deno stops launches. Check on FRESH or RECOVERED. Stop owned monitors at close.

### Review and decisions

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. If galaxy-brain is
already active, block dependent work for a decision. Never give your own work to a weaker model or lower effort.
Consider same-model, same-effort parallel help where useful, isolating writers in separate worktrees or jj workspaces.
Integrate their work yourself. The reviews required by `plans/AGENTS.md`, "Sub-agents this file requires", including
resume, cold reads, spec and user-facing text, and the selected PR review retain their prescribed models and effort. Use
native agents or scode-harness-shellout for models unavailable natively.

Keep a linear jjstack of small draft PRs on main@origin or this plan's own resumed stack. Stay on the step 6 base
through delivery. Use bookmarks `plan/delete-refusal-messages/<nn>-<short-name>`. Restructure the owning PR for
corrections, including earlier runs' open PRs. Avoid intermediate churn. Leave every PR in draft. Never mark one ready,
merge, or edit plans during execution. Leave website docs pages and screenshot specs alone. Follow `AGENTS.md`,
"Conventional Commits", "Changelog fragments" and "Tests and validation". Remove just the assigned TODO in the last code
PR.

Before finishing each PR require a single fresh-context Opus high reviewer. Supply the runtime checkout root, commit
range or bookmark, goal and acceptance criteria, applicable instructions including the test-authoring checklist verbatim
for test changes, a private findings path and this charter. Check correctness, bugs, missed cases, broken invariants and
failures against the goal. Check design fit, simpler alternatives and idiomatic code. Report most severe first with
file, quoted code, problem and smallest fix. Write only the named findings file and touch no VCS state. Resolve findings
before continuing.

Before a substantial departure or another round of repeated repairs to the same component, reassess necessity with an
independent fresh reader at your model and effort. Reuse a suitable checkpoint. Supply the request, decisions, outline,
current diff, departure, reason, simpler alternative ruled out and private findings path. Give the reader this charter.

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

Bound delegates to the outline. Have them return unapproved work unimplemented, explaining dependencies, checks and
gaps. Decide routine forks, including close reuse choices within scope after reassessment, and record consequential
choices and alternatives as DECISION. Drop unnecessary machinery. Never ask questions in conversation. A material scope
change, weaker guarantee, omitted requirement or missing authorization without an agreed fallback blocks dependent work.
Continue independent work, then use step 10. Neither a review nor a log grants permission. If scope narrows remove
excluded work and gates. Put useful observations and remaining ideas in the report.

Done means every acceptance criterion and applicable Decision holds across open draft PRs that passed review. Follow
step 11 for whole-stack review, wording review and delivery. The report is the closing procedure.

## Spec compliance

Planning review found no rule to change. Apply the whole-stack review in `plans/.agents/executing.md`, "Executing one
plan", step 11, and `.agents/spec-compliance-review.md`, "Repeating a review". Block for any unlisted rule change that
needs the maintainer. Verified local wording and spec corrections don't restart code or scope review or unaffected
tests.

### Must honor

- R-0GZCQ, R-A2RY0, R-Y06B7, R-VVQ91. Explain the failure and the applicable remedy for the surface involved.
- R-FECXS, R-JTD92, R-JGQCF, R-NNGTQ. Keep the existing checks for hidden tabs, failed runs and unanswered hosts. Stop
  can use an observation that doesn't settle Delete.
- R-1P2ZG, R-M9NRD, R-PAD9D, R-GPRZM, R-R9KTJ. Keep blocker precedence, damaged-record handling, confirmation and
  recovery advice. Unconfirmed cleanup still keeps the session under the same limits.
- R-QNMRT, R-EEMBV, R-MARCS, R-FDKYK, R-FYA95, R-DMQQK, R-DCQ1C, R-1THJK, R-75GZX. Use the recorded and held hosts as
  before. Leave foreign processes alone.
- R-ESHTV, R-HQRVS, R-BXHPM, R-S6111, R-BY6RJ, R-J8B55, R-0AP6W. A matching socket name is a candidate. It proves
  neither role nor signal identity. Distinguish a connection failure from evidence of a helper.
- R-SMVSX, R-NJAEC, R-4ZJMK, R-KQHJK, R-N0Z5E, R-CF6Z6. Preserve exit publication, child status, ownership and pinned
  process roots.
- R-7FHN1, R-P4JPM, R-YDVED, R-KW9AD, R-7KBNE. Retain a verified exit through silence. A live answer supersedes it.
  Neither hiding nor a failed close proves exit or cleanup.
- R-06A3M, R-6EKEX, R-WQRM7, R-W9XEF. Preserve rechecking, adoption and recovery after restart.
- R-W8GJX, R-6Z86Z, R-66XZH, R-X6EM7 and `crates/terminal-host/SPEC.md`. Keep the same evidence for contact, helper life
  and child exit.
- R-MSEN9, R-9BG71, R-SBZ3E, R-7KJS4, R-A4QZ1, R-K3WPG, R-W1MDY, R-4QCZA. Preserve teardown and the limits of consent
  and overrides.
- R-X6VMT, R-W9PAV, R-BV9CM, R-SQN98, R-PEVNX, R-ATZEG, R-W8CDF, R-1TMAS, R-GB343. Preserve tab names, identity,
  lifetime, silent cleanup and retry limits.
- R-399SH, R-BE18C, R-R013M, R-YFS7C, R-R73TB, R-HHW48, R-HTBMC, R-4NHYT. Keep typed errors and markers. Preserve when
  an additional warning can appear.
- R-XSZ2K, R-YJHT6, R-WEFWM, R-6DFVM. Preserve agent consent and refusal delivery, escaping and bounds.
- R-87FAP, R-1CJK0, R-MSM0D, R-PHXYW, R-5ET5A, R-WBB7X. Preserve separate bulk, environment, Stop and Replace outcomes.
- R-1N89H, R-QV14R, R-5ZTSZ, R-CP3RF, R-BBMQG, R-JEEEJ, R-068V0, R-1QASV, R-KC3RE. Surface late failures and preserve
  deadlines and notices without implying rollback.
- R-A91E5. Use real terminal hosts for supervisor tests that need them.

### Must change

None.

### Concerns

R-3BX7G and R-6D400 don't apply. Only display prose in existing fields changes. No handshake, wire, snapshot, tag or
adoption semantics change. R-ZM4W8 and R-QMPWJ don't apply. There's no new stored state, default, fixture, path, restart
or resume requirement. R-RDJKN and R-C5698 don't apply. No site, installation, bundle or updater change.

Yes, an agent can see the corrected refusal in its terminal. See `CONTRACT/agent-cli-core.md` and
`crates/SHARED/agent-relay.md`. No taught command changes. No new outbound connection, credential, trust decision,
destructive action or per-harness or provider branch.

## Release note

No release note needed.
