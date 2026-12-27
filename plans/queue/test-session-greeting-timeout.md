# Test a session connection that times out after a greeting

## Settled request

- **Test a session connection that times out after a greeting.** Exercise the full session connection path. Assert
  timeout independently of shell exit and verify that host output stays private outside the in-app report. From plan
  `ignore-remote-shell-startup-banners`.

## Implementation and acceptance

In `crates/farhelm-helm/src/manager.rs`, extend coverage beside
`a_timeout_during_shell_startup_keeps_the_private_excerpt`. It cancels a read and constructs a timeout snapshot itself.
Exercise the real manager path through SSH startup scanning, hello wait, timeout classification and publication to Hosts
instead.

Reuse `ObservedSshTransport`, `diagnostic_ssh_program` and the marker test's clock control. Print a distinctive harmless
greeting without a marker, signal readiness on stderr, then keep stdout open without echoing input. Bound the wait for
the full greeting in the first dial's `stdout_lead()` and verify the child has not exited. A stderr signal alone cannot
order the pipes. Release extra diagnostic owners before advancing the paused clock through `CONNECT_ATTEMPT_TIMEOUT`.
Observe the first retry wait before another failure can replace the report. Shut down and join the manager. Avoid live
SSH, timing guesses and process environment changes.

Require independent evidence of the attempt deadline, the startup timeout diagnosis, actionable advice and unknown exit
status. Reject EOF diagnosis or an invented exit. Require bounded escaped greeting evidence in
`connection_failure.detail` for Hosts and Copy. Ensure it stays out of `last_error`, agent-visible errors, row Debug and
captured logs including span fields. Assert the failure event was actually captured. Keep the existing projection and
overflow coverage. No production changes.

## Execution

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest Git worktree or jj workspace, including a Git file. On
mismatch stop before writing anything, including the log. Report the need to start inside Farhelm. Resolve project paths
from that root.

Follow `plans/.agents/executing.md`, “Executing one plan”, and `plans/.agents/outside-files.md`, “Files outside the
repository”. After claiming, resolve `plan/test-session-greeting-timeout` with
`cargo xtask records path plan/test-session-greeting-timeout`. Invoke `agent-resumeable` on the absolute path of its
`log.md`. Start fresh if absent. Otherwise read it all, reconcile with the current goal, Decisions, VCS and open PRs,
and resume after the step 7 check. Keep handoff material in the record's `notes/`.

Immediately after log setup, before any delegation, follow the binding Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve its bundled `scripts/watchdog` with `realpath`. Put
`farhelm-plan-test-session-greeting-timeout-watchdog.json` in the executing checkout's parent directory, outside the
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
step 6. Stay on that base through delivery. Use `plan/test-session-greeting-timeout/<nn>-<short-name>`. Restructure the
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

- R-XTWEW — Explain the stalled startup, advise silence and keep the excerpt private.
- R-H3RQE — Keep bounded escaped command evidence in Hosts and Copy only, preserving the ordinary stderr relay.
- R-FNM4N — Keep the failed step and SSH evidence separate from ongoing retries.
- R-HJNNB — Keep automatic retry and later re-probing.
- R-K0SBY — A failure before any question retries automatically.
- R-0GZCQ — Give actionable advice.
- R-BN9KY — Preserve operational evidence without weakening disclosure boundaries.
- R-X0VQ2 — Keep the reconnection trail.
- R-YNDD0 — Observe structured tracing.
- R-57E84 — Include host span context.
- R-BZN5Z — Identify the destination on the event.
- R-SKZ9H — Observe Connecting during active retries.
- R-VDBMV — Read consistent status and client availability.
- R-H1KS5 — Exercise the registered host's own actor.
- R-VW8GB — Join the manager's actors on shutdown.
- R-D77PC — Use the real 20-second attempt budget.
- R-6Y9YG — Carry the startup diagnosis through normal retry.
- R-Z4DX3 — Preserve evidence across attempt cancellation.
- R-542A7 — Observe the first backoff before a new dial.
- R-PGBW2 — Expect Waiting to connect during backoff.
- R-D97SY — Preserve the private stdout excerpt limits and escaping.
- R-GZX6D — Bound and escape diagnostic copies.
- R-18MN3 — Never invent an exit code.
- R-V5KSH — Apply numeric diagnoses only on actual exit evidence.
- R-WAPH7 — Prefer observed startup output over login uncertainty.
- R-9T0QR — Distinguish a completed hello from pre-hello evidence.
- R-PY2WX — Permit the existing bounded stderr relay.
- R-SGMFC — Keep current stderr out of live progress.
- R-S0XTZ — Use ordinary stderr readiness within the retained tail.
- R-N62D5 — Leave the start marker absent and framing pending.
- R-YAGP2 — Use the child connection's own diagnostic observations.
- R-TJX56 — Add no exit-settlement delay to expiry.
- R-X35DS — Drop extra child owners before cancellation.
- R-85V5V — Check the non-connected refusal without queueing.
- R-NBDPZ — Keep the displayed diagnostic as the source for Copy.
- R-07RYQ — Preserve GUI escaping of untrusted text.

### Must change

None. Keep the existing promises and add the regression coverage above.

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

No release note needed.
