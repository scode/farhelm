# Can a program outlive a session deleted during Restart?

## Goal

**Check whether deleting a session during Restart can leave processes running.** Trace how a directly integrated agent
can start and then find its session deleted before Farhelm records success. Check whether the normal controls or another
deletion path can cause that timing. Compare terminal sessions. If reachable, test whether the agent or a program it
started can survive shutdown and what would clean it up. Distinguish a real race from a missing session forced by a
test. From plan `failed-restart-cleanup-record`.

## Settled choices

The maintainer wants evidence of whether a real race can leave processes behind. Investigate this independently of the
work on failed starts. No change to process cleanup is authorized by this plan.

## Implementation outline and acceptance

Investigation only. In `crates/farhelm-supervisor/src/service/core/direct_agents.rs` start at a replacement that started
but whose `ConfirmRunning` returns `Ok(None)`. Distinguish a missing row from a store error and a failed start. Compare
`tear_down_relaunch_deleted_meanwhile` in `host_restart.rs`. Trace actual supported callers of Restart and Delete and
every relevant way to remove that session's row during this window, including paths outside ordinary Delete. Check the
lifetime of the per-session exclusion and the store transitions. Check `restart_session_named` in `core.rs`, the Delete
handlers, Replace, agent requests, environment deletion and store writers including retry rollback and generation
checks. Distinguish a missing row from a temporarily absent in-memory entry or a stale generation.

Compare two terminal tests under `crates/farhelm/tests/e2e/`. `restart_under_concurrency.rs` issues a real Delete during
the earlier sweep. In `host_relaunches.rs`, `a_restart_that_loses_to_delete_ends_both_hosts` forces removal through the
store after the replacement starts. A forced missing row cannot establish reachability.

If reachable, identify the triggering sequence and use existing supervisor fixtures and deterministic synchronization in
isolated tests to exercise it. Track the hosts, replacement agent and a program it started separately. Check the
previous host too, since this branch returns before the usual shutdown of that host. Verify what survives shutdown and
what can still clean up later, distinguishing process-tree checks, recorded scope cleanup and host shutdown, and limits
by platform. Use only test-owned resources, clean them up even on failure, and keep useful passing tests without
asserting that leaked processes are desirable. Retain reproduction evidence in the record. If unreachable, give the
concrete reason for each relevant path and avoid contriving a new race. State evidence limits and any unresolved case.
Report whether a fix is warranted and the smallest next step.

One PR removes this TODO and includes any worthwhile test coverage. If there is no useful permanent change beyond
removing the TODO, include the evidence in the PR rationale and report. No behavior changes, new retries, startup
cleanup, locking or unrelated refactoring. No dependency on the failed-start sharing plan.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/restart-delete-processes` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-restart-delete-processes-watchdog.json` in
the executing checkout's parent directory outside the record. Reconcile an earlier fresh sampler first. Stop it via
recorded handles where possible or its verified status PID before starting your own. Never run two against one file.
Record paths, handles, delivery method and running state in the log and each handoff. Ignore unrelated callbacks.

Run `observe --status <file>` first and `sample --status <file>` second. Sample every 60 seconds with one `--path` each
for checkout root, home, system temporary directory, status directory, session scratch and any additional worktree or
build on another filesystem (restart to add it). Keep default thresholds. Disk alerts below 5 GiB (a quarter on disks
smaller than 20 GiB) or below both 10% and 20 GiB. Memory including cgroup alerts below both 10% and 4 GiB. Expect
another alert at each further quarter lost and one on recovery.

- In Claude Code use paired 30-minute Monitors. Treat every line as a notification. Rearm both on expiry or restart,
  observer first, then check. Unexpected exit is a failure.
- In connected Codex use separate `skillette-codex-wake-on-exit` runs, observer with `--exit-on-event`, then sampler.
  Check and keep working. Acknowledge each matching callback at turn boundaries. Rearm an observer on exit 10. On STALE
  also stop the hung sampler by handle, inspect its output for alerts and restart sampling. Sampler exit is a failure.
  Use owned handles to stop both on close.
- Before real monitoring each session verify with fresh scratch files and `--interval 5` through the same mechanism.
  Prove `--synthetic-alert` delivers ALERT, killing a test sampler by its recorded PID reports exit, and an observer
  started before a `--stall-after 2` sampler reports STALE within two intervals of the missed sample. Stop the test
  runs. If verification fails or neither method is available (including one-shot Codex), log why and use a plain
  background sampler with boundary checks. No timed polling or longer interval.

Run `check --status <file>` after arming, before each workload launch including on resume, on delegate returns, at PR
boundaries and at handoff. ALERT, WORSE or shortage pauses launches. Free owned gated workspaces and caches, wait for or
stop the responsible delegate, and check again. STALE, ERROR, unexpected exit, missing Deno or unreadable data also
pause launches until monitoring works and check passes. Stop hung samplers before restarting. Log unresolved shortages
or repeated startup or read failures as blockers and leave launches paused until the next natural boundary. RECOVERED
and FRESH need only a check. Stop owned monitors at close.

### Scope and delegation

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active, stop
that mode under the repository's explicit no-workhorse instruction. Never send your work to a weaker model or lower
effort. Consider same-model, same-effort agents for independent work where useful, isolating conflicting writes in
separate worktrees or jj workspaces and integrating yourself. Use native agents or `scode-harness-shellout` when the
demanded model is unavailable natively. You own the stack. The required resume check, cold reads of blocks and reports,
spec-compliance and user-facing text reviews in `plans/AGENTS.md`, "Sub-agents this file requires", and the review gate
below retain their own requirements.

Before a substantial departure or another round of repeated repairs to the same component, reassess necessity with a
fresh reader at your own model and effort. Reuse a suitable independent checkpoint. Give the request, decisions,
outline, current diff, proposed change, reason, simpler alternative ruled out and a private findings path. Use this
charter.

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

Keep delegated tasks within the outline. Have agents report new dependencies, checks and incomplete work without
building unapproved mechanisms. Decide in-scope forks including close reuse decisions after reassessment. Remove
unnecessary machinery. Follow the agreed scope if narrowed and remove excluded work and gates. A scope increase,
weakened guarantee or omitted requirement needs an agreed fallback or explicit decision. Neither a review nor the log
grants approval. Continue independent work, then block under step 10 when required. Never ask questions or offer
optional work in conversation. Decide and log or block. Report caveats and possible follow-ups.

### PRs and review

Use `jjstack` and steps 6–11 of "Executing one plan". Build a linear stack of small coherent draft PRs on the step 6
base from `main@origin` or this plan's own resumed PRs only. Stay on that base through delivery. Use
`plan/restart-delete-processes/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work.
Avoid temporary churn. Follow root `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation"
and the instructions for touched paths. Give test reviewers the full test-authoring checklist. Keep tests from changing
the runner's environment. Leave the live installation, website docs and screenshot specs alone. Never edit `plans/` by
hand. Remove the covered TODO in the last PR.

Before finishing each PR require one fresh-context **Opus 5.5 at high effort** reviewer. Supply the actual checkout
root, range or bookmark, acceptance criteria and private findings file. Give this charter. Review correctness including
bugs, missed cases, invariant breaks and wrong behavior against acceptance criteria. Assess design fit, simpler
alternatives and idiomatic code in each language. Write findings to the named file, most severe first, with path, quoted
code, problem and smallest fix. Change nothing else and touch no VCS state. Address findings before moving on.

Check claim and push records before each bookmark push. Never mark ready or merge. Done means the open PRs together meet
the goal and latest decision, each through its review gate. Follow step 11 for the whole stack, required wording review
and report, then close per step 12.

## Spec compliance

Use `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and `.agents/spec-compliance-review.md`,
"Repeating a review". Block for any unlisted change needing maintainer approval. Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected checks.

### Must honor

- R-B1H60, R-A0APH, R-RZ3CE, R-EMX7P, R-V1P6N. Trace the session claim and actual management admission, including
  queuing and refusal.
- R-HSF8C, R-D2PVJ, R-2VF7V, R-YZJ61, R-RDTSP, R-9A5TQ, R-5S878, R-KZ016, R-C0AHZ. Separate a started replacement losing
  its row from a failed write, stale observation or failed start. Keep the terminal-specific teardown and the shared
  narrow conditions for a scope retry distinct.
- R-399SH, R-3J0VK, R-5HNEH, R-S3E58, R-BDF96, R-GYT7W. Include guarded and environment paths when tracing removal and
  distinguish a seal or reservation change from deletion.
- R-W1MDY, R-1N89H, R-DCQ1C, R-QNMRT, R-BYFGV, R-FYA95, R-BQ832, R-RS0C3. Preserve ordinary Delete's sweep and host
  teardown before row removal and Restart's treatment of previous runs and tabs.
- R-SCDAF, R-KQHJK, R-QKWRB, R-SCC4F, R-4TAK1 and terminal-host SPEC “Ending”. Distinguish runtime closure, host
  shutdown, child exit and process-tree death.
- R-6EZDQ, R-91B8Y, R-YQ043, R-V41AF, R-VWAAM, R-EWWP0, R-SB991, R-A2RY0, R-TMNM3, R-M2CHK, R-XJFA6. Evaluate survivors
  within the applicable scope, process identity, marker and fault limits.
- R-TTSY5, R-W2DBV, R-SQ6T4, R-7T76F, R-3QJK3, R-45HRB, R-QGMNC, R-SC37A. Check exactly which pending generations get a
  retry and which recorded hosts startup deliberately leaves alone.
- R-A91E5, R-JYCGP. Use the existing real-host and conversation fixtures where applicable.
- R-S6GA7 — Accepted mutations stay server-owned after disconnect.
- R-CWTPV — Keep work on the server task through completion.
- R-97TAW — Authenticated helm mutations retain router ownership.
- R-MBRDM — A host timeout is a reply, with no proof of cancellation.
- R-7NVTN — Keep existing startup recovery and inter-process locking within their approved scope.
- R-JZ3D1 — Only rely on recorded test process numbers within their owning run.
- R-AZJV7 — Preserve bounded product PID handling and the test-only allowance.
- R-B7SE2 — Use owned test state with its host teardown and retention semantics.
- R-TPVZ8 — Use real terminal hosts for integration evidence.
- R-FXRS8 — Account for the state-directory claim through runtime teardown.
- R-WKWRY — Retained tests keep Clippy green.
- R-Y06B7 — The supervisor owns the hosts, which can outlive it.
- R-DCCV6 — Distinguish healthy-filesystem races from storage failure.
- R-0GZCQ — Keep failures visible to the caller.
- R-GB343 — Keep the direct main surface distinct from its terminal tabs.
- R-RRTQ6 — A supervisor restart permits the live agent turn to continue.
- R-6YE9T — Include the lifecycle variants available to the client.
- R-DEXZZ — A pending action or open confirmation excludes competing actions in the UI on that session. Opening it
  remains possible.
- R-NJQ00 — Other sessions remain usable.
- R-5ET5A — Replace creates first. Failed creation preserves the source and failed removal reports both sessions.
- R-FZD2N — Replace with has the same source removal contract.
- R-CBH9A — Shell tabs survive Restart.
- R-CH7N8 — Bulk actions route to ordinary Restart or Replace.
- R-YRP81 — Per-host serialization is per batch.
- R-7VQSH — Accepted rows stay pending until complete.
- R-9BG71 — Recheck destructive preconditions at execution, including the current direct run and tabs.
- R-A4QZ1 — Consent after exit covers leftover jobs within containment limits.
- R-NP5JC — Agents may target other sessions under ordinary rules and environment limits.
- R-CRBR1 — Agent Restart requires an explicit resumable target and consent if working.
- R-B9YFG — Agent Restart revalidates and uses the stored launch.
- R-NBH5C — Self-restart can lose the reply without proving success.
- R-XSZ2K — Agent Delete shares ordinary teardown.
- R-YJHT6 — Respect Delete’s stop-consent requirement and verified leftovers exception.
- R-WEFWM — Hold deletion to its approval card.
- R-1SZ6C — Exclude self-delete.
- R-91RPV — An agent Delete refuses a target with an in-flight agent command.
- R-M2GWR — A lost agent Delete reply leaves the outcome unknown.
- R-S3KVR — Delete denies waiting requests of the target first.
- R-S1HJ8 — Agent permissions never loosen checks on user requests.
- R-4TE2D — The asking session’s mutation fence precedes authentication. UI Delete and Replace wait on that fence.
- R-3GFG3 — Agent Delete tries the target’s agent-request fence without waiting.
- R-568QD — Both relay and helm refuse self-delete.
- R-J2N01 — Work may outlive the asking link and its fence.
- R-XMMNT — The CLI deadline alone does not release that fence.
- R-KC3RE — Compare agent and REST behavior only on their shared operation.
- R-NE49M — Connected environment Delete waits for commands and checks for a last session in one step.
- R-SQ92G — Respect ordering of sandbox Replace admission and deletion or seal.
- R-9DAVH — Environment Delete can continue after a bounded reply.
- R-1CJK0 — A slow Delete can still take effect.
- R-T9JPD — Distinguish unsent requests from unanswered ones.
- R-313KE — Container session Delete uses the seal path.
- R-CH25D — Environment agents act within their environment.
- R-G6MD5 — Neighbor deletion uses ordinary teardown and keeps the environment.
- R-2YMN1 — Agents elsewhere cannot delete an environment session.
- R-TA5D5 — Unresolved checkout deletion preserves the directory.
- R-8NVQA, R-2AHS7, R-8J5JV, R-RG0ME. Exercise supported Restart paths with the ordinary eligibility, consent and
  lifecycle checks.
- R-BB0YW. Preserve the session claim across settlement, restart and old-host handling.
- R-K3WPG, R-GPRZM. Judge deletion by tree, recorded hosts and row in order, allowing visible retryable failure.
- R-M429Y. Keep caller consent, agent fences and target serialization distinct.
- R-6JWHW. Count restarting rows and distinguish session deletion, sealing and whole-environment removal.
- R-690V3, R-TC54G. Cover ordinary descendants within containment limits.
- R-W8GJX and the terminal host's “Ending”. Verify host, agent and descendant independently.
- R-CKFZJ, R-ZS4XF, R-3PDFZ. Attribute later cleanup only to an applicable mechanism and preserve live record-only hosts
  outside the approved retry.

### Must change

None.

### Concerns

- R-3BX7G — No change to messages, streams, hello or stored launches. No compatibility fixture changes.
- R-6D400 — No change to the host wire, adoption, replay, snapshots or checkpoints.
- R-RDJKN — No site or feedback change.
- R-ZM4W8 — No default, state format, row meaning or survival change across a helm, supervisor or desktop restart.
  Existing behavior is observed.
- R-QMPWJ — No changed input or path needed by a running session or resumed conversation after an update.
- R-C5698 — No installer, bundle, updater or publication change.
- No agent CLI or terminal behavior change. No new connection, credential, trust decision or destructive capability.
  Tests use existing operations only on owned resources. No new harness or provider dispatch.

## Release note

No release note needed.
