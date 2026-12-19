# Check for a late start after Restart fails

## Goal

**Share the checks for a session that could still start after Restart failed.** Cover terminal and direct-agent restarts
where the helper that starts the replacement might still be running. Check how Farhelm stops that helper and checks
again for a newly started session. Share the common checks where the evidence and timing agree. Keep the different
cleanup order and keep the tests even if sharing would hide a difference.

## Settled choices

The maintainer wants the common decision shared where it really is the same. Keep the tests even if no further sharing
helps. Preserve behavior except for demonstrated drift in that exact decision, subject to the brief and normal approval
requirements. This plan can run alongside the investigation of deletion after a successful start.

## Implementation outline and acceptance

Start in `crates/farhelm-supervisor/src/service/core/host_restart.rs` and `direct_agents.rs` where a replacement start
fails and a host may remain. Follow the attempted shutdown, recorded starter check and subsequent socket check through
`host_launch.rs` and both clients. Both already use `fence_starter` and the underlying connection checks. Compare
`confirm_failed_restart_host_gone` and `fence_failed_direct_restart_start` after shutdown succeeds in the
`HostLeft::MayRemain` case. Identify the evidence that makes absence trustworthy, how the callers handle a host
answering late, and what remains uncertain when the starter or socket cannot be settled.

Cover both paths with paired tests using existing fault hooks, fixtures and real decisions. Exercise a confirmed end and
uncertainty about a late start, including why an initially vacant socket cannot settle it. Pin meaningful ordering and
the resulting replacement or previous run state and retained evidence. Reuse coverage that already proves a case. Use a
synchronization point such as `launch_starter_waiting` to arrange a late answer without sleeps. The second check must
neither shut that answer down nor let the caller treat the launch as gone. Distinguish what tests of the helpers prove
from what caller tests prove. Keep each host's record parsing, held sockets, identity checks, protocol, retry timing,
errors, process roots and cleanup order. In particular the terminal can stop short of a sweep while the direct path can
sweep and still be uncertain. Keep checks on the same sides of awaits and locks, without extra I/O. Don't infer deletion
from a lookup failure or change when cleanup is recorded.

In one small PR with the tests, share any remaining identical decision where evidence and timing match. Keep tests alone
if the rest would merely wrap the existing shared check or need a common lifecycle abstraction. For any drift correction
allowed above, provide evidence and a regression test in a focused fix PR explaining the intended behavior. Report
unrelated issues separately. No new startup cleanup, locking, ownership markers, adoption or changes to successful
starts or Delete. Reassess what can still drift and whether more sharing would hide differences. Stop before
generalizing when to restore a previous record. No dependency on the separate investigation.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/restart-helper-checks` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-restart-helper-checks-watchdog.json` in the
executing checkout's parent directory outside the record. Reconcile an earlier fresh sampler first. Stop it via recorded
handles where possible or its verified status PID before starting your own. Never run two against one file. Record
paths, handles, delivery method and running state in the log and each handoff. Ignore unrelated callbacks.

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
`plan/restart-helper-checks/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work.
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

Read the linked brief. Report what this increment taught you and recommend the next step or stopping. Leave the brief
and any successor TODO to review.

## Effort

`efforts/failed-restart-cleanup.md`

## Spec compliance

Use `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and `.agents/spec-compliance-review.md`,
"Repeating a review". Block for any unlisted change needing maintainer approval. Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected checks.

### Must honor

- R-RDTSP, R-M7PMV, R-M9NRD. Keep the separate record formats, socket location and pinned starter recorded before the
  spec.
- R-9Q4QD, R-9K9QQ, R-JNRMR, R-T7MEZ, R-QGEBR. Keep directory validation, spawn exclusion and fresh file and socket
  checks for removal.
- R-0P9G7, R-BTB50, R-02JKD, R-ESHTV, R-HQRVS, R-BXHPM, R-J8B55, R-BY6RJ, R-SCC4F. Fence the recorded starter before
  accepting a vacant socket. Preserve client deadlines, process search, verified signals and positive evidence of
  termination.
- R-30NDZ, R-NFG8B, R-6JZWR, R-K6QFQ, R-1PMHJ, R-HQJ57. Preserve tag and ownership checks. Never displace an active
  runtime or adopt a stale host on uncertainty.
- R-BQ832, R-KQHJK, R-9A5TQ. Preserve direct child pins across the check, the different sweep decisions and the exact
  conditions for a pending cleanup after proven deletion.
- R-RZQAY, R-ZWW0Y, R-H47Y8, R-XKDVE, R-C0AHZ, R-KZ016, R-D2PVJ, R-HSF8C, R-NMG3V, R-KS6WW. Only a definitive failure
  permits restoration. Keep the advanced generation, evidence and host-specific runtime or terminal state.
- R-6EZDQ, R-91B8Y, R-A2RY0, R-TMNM3, R-V41AF, R-YQ043, R-VWAAM, R-SB991, R-M2CHK, R-XJFA6. Keep current cleanup
  coverage and limitations, including reporting unconfirmed cleanup.
- R-RZ3CE, R-R68CG, R-9QPBX, R-RS0C3, R-TTSY5, R-W2DBV, R-SQ6T4, R-3QJK3, R-45HRB, R-MARCS, R-FYA95. Leave tab,
  earlier-launch, Delete, startup retry and reclaim decisions intact.
- R-R9RPJ, R-1QVQG, R-T7TZV. Keep slow waits off terminal, listing and status paths.
- R-66XZH, R-6Z86Z, R-Q3EPQ, R-QKWRB, R-D5JYH, R-SNEXS and the terminal host specification. Preserve both permanent host
  contracts and the two-stage launch model.
- R-A91E5, R-JYCGP. Use real hosts for real terminals and the test conversation seam where needed.
- R-AZJV7 — preserve the process identity across waits and revalidate before signalling.
- R-JZ3D1 — confine fixture process control to the same test run.
- R-7NVTN — keep the approved startup retry scope and add no interprocess coordination.
- R-S6GA7 — the supervisor owns the accepted Restart through cleanup.
- R-48XTJ — share no harness-specific decision in common code.
- R-R73TB — preserve the caller's distinctions between absence and unavailable or inconclusive evidence.
- R-0GZCQ — tell the client what failed and what could not be confirmed.
- R-X0VQ2 — keep process lifecycle and resume diagnostics.
- R-YNDD0 — keep structured tracing.
- R-AC1JV — the supervisor logs host events.
- R-Y06B7 — the supervisor manages its own hosts' processes.
- R-VVQ91 — preserve the main surface, durable session metadata and independent shell tabs.
- R-DCCV6 — add no recovery machinery for filesystem faults.
- R-B7SE2 — use owned state for supervisor tests and retain uncertain cleanup.
- R-GB343 — keep direct-agent and shell-tab surfaces distinct.
- R-0HQSX — preserve the exited agent's transcript on definitive restoration.
- R-RRTQ6 — do not interrupt live turns across supervisor restarts.
- R-CBH9A — Restart spares shell tabs.
- R-Y0HXW — leave unconfirmed launches without a main handle intact for later settlement.
- R-MSEN9 — do not widen what the Restart authorized.
- R-9BG71 — keep supervisor liveness guards and run identity checks.
- R-NKQG2 — restore only after a definitive failure. An ambiguous terminal restart has no published main terminal.
- R-YZJ61, R-4PGFK — retain host-specific record formats, the first stage's start identity and evidence for an unsettled
  launch.
- R-P9XSW, R-906SP, R-57NB0, R-A2BX8 — keep the shipped host protocols, tags and process setup.
- R-SCDAF — retain the recorded scope and each caller's process roots, including the direct child pinned before
  shutdown.
- R-46B1R, R-8570K, R-VYRDE, R-TK73X — leave tabs, adoption, successful restart and history/transcript behavior alone.

### Must change

None.

### Concerns

- R-3BX7G — no. No wire, default, launch or fixture format changes.
- R-6D400 — no. Same host greetings, tags, adoption, playback and checkpoint readers.
- R-RDJKN — no. No web, announcement or feedback change.
- R-ZM4W8 — no. Existing state, cleanup obligations and what survives a restart stay fixed.
- R-QMPWJ — no. The running-sessions path trigger caught this code. No old input, conversation, path or running-host
  dependency changes.
- R-C5698 — no. No installer, updater, uninstall, release or bundle change.
- Component compatibility, restart survival and installation checklist — no for the reasons above. No CLI or terminal
  content change, outbound connection, credential flow, trust decision, additional destructive action, per-harness or
  provider branch. No unknowns.

## Release note

No release note needed.
