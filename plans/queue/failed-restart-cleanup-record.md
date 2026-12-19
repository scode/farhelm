# Record cleanup after a failed restart

## Goal

Share the decision to record cleanup after a failed restart. Cover a present session, a confirmed deletion and a failed
lookup for terminal and direct-agent sessions when process cleanup is uncertain. Share the decision where that makes the
evidence clearer. Keep the tests even if it doesn't. Leave process and socket operations alone.

## Settled choices

The maintainer chose to share only where clearer. Tests alone are a valid outcome if an extraction would obscure which
evidence is available. The maintainer permits a behavior change only for demonstrated drift in the exact rule being
consolidated. Correct it here in a focused fix PR with a regression test and evidence for the intended behavior.
Existing spec and approval requirements apply. Preserve everything else. Report unrelated bugs separately.

## Implementation outline and acceptance

Extend the paired cases in `service/core/host_restart.rs`. Preserve each caller's test for an unresolved recorded
replacement scope. For terminals this includes uncertainty about the host or launcher that prevents the sweep, or a
failed sweep. For direct agents only a failed sweep with a recorded scope qualifies. A successful direct sweep with an
uncertain launcher stays ambiguous but adds no obligation. An unscoped failure never qualifies. Once the caller has that
evidence, only a lookup proving deletion warrants the write. Test present, absent and failed lookups in each path with
the write still functional, asserting the exact session and generation. Reuse the terminal lookup result, keep the
direct lookup conditional. Use the existing store write. Share the recording decision and write only if a small private
routine consuming the lookup result makes the evidence clearer. Otherwise retain tests alone. Preserve terminal error
context and direct logging, lock/await boundaries, no extra I/O, launch evidence and disposition, all process, identity,
socket and protocol work, and the separate teardown on already-proven deletion at confirmation. No startup or Delete
change. One PR.

Move the common obligation into the existing host launch contract as specified below, even if the tests are the only
code change. Both callers already depend on that contract. Keep startup eligibility unchanged.

Start at `crates/farhelm-supervisor/src/service/core.rs` and `core/direct_agents.rs` around
`leave_failed_direct_restart_scope`. Use `SessionStore::record_pending_scope_cleanup`. A shutdown failure after a
successful sweep at terminal confirmation adds no obligation. A failed lookup must leave the write path functional in
tests so a missing write proves the decision. Preserve differences in errors. No host lifecycle abstraction.

Reassess whether sharing reduced the chance of divergence while keeping the different evidence visible. Stop before
changing launcher fencing, socket checks or record restoration.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/failed-restart-cleanup-record` after claiming. Follow `plans/.agents/outside-files.md`,
"Files outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the
whole log and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off.
Follow `plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any
later decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve
`farhelm-plan-failed-restart-cleanup-record-watchdog.json` in the executing checkout's parent directory outside the
record. Reconcile an earlier fresh sampler first. Stop it via recorded handles where possible or its verified status PID
before starting your own. Never run two against one file. Record paths, handles, delivery method and running state in
the log and each handoff. Ignore unrelated callbacks.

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
`plan/failed-restart-cleanup-record/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed
work. Avoid temporary churn. Follow root `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and
validation" and the instructions for touched paths. Give test reviewers the full test-authoring checklist. Keep tests
from changing the runner's environment. Leave the live installation, website docs and screenshot specs alone. Never edit
`plans/` by hand. Remove the covered TODO in the last PR.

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

- R-TTSY5 keeps startup retry confined to the approved case.
- R-W2DBV fences the recorded starter before trusting the scope check.
- R-7T76F protects a reused ID by limiting cleanup to the exact scope.
- R-3QJK3 retains the obligation until both checks pass.
- R-SCDAF keeps the scope on the launch.
- R-RDTSP preserves the pinned launch record before spec delivery.
- R-JNRMR preserves the host scan lock boundaries.
- R-RZ3CE settles earlier recorded starts as before.
- R-RZQAY keeps unresolved host records through cleanup.
- R-H47Y8 keeps definitive restoration and the orderly-stop exception.
- R-ZWW0Y keeps ambiguous failures launching while the row survives.
- R-XKDVE keeps records until scope and sweep settle.
- R-C0AHZ restores the prior launch only after definitive failure.
- R-KZ016 preserves the terminal distinction after failed start.
- R-BQ832 keeps direct-agent unwind, evidence and ambiguity.
- R-BYFGV leaves verified surviving launches to Delete.
- R-45HRB keeps pending records outside ordinary agent-host reclaim.
- R-QGMNC keeps record-only hosts outside recovery except for the approved retry.
- R-ZS4XF preserves running terminals after database rollback.
- R-S9BVK preserves the reclaim deadline.
- R-CKFZJ protects host records at startup.
- R-MARCS leaves unheld record settlement intact.
- R-DCQ1C preserves Delete's coverage of both kinds of host.
- R-W1MDY keeps the row through Delete's process cleanup.
- R-KQHJK preserves pinned sweep roots.
- R-BY6RJ preserves signal identity checks.
- R-6EZDQ preserves session-wide cleanup.
- R-91B8Y keeps teardown responsible for descendants.
- R-YQ043 preserves the containment limits.
- R-V41AF preserves fallback sweep conditions.
- R-TMNM3 requires confirmation under each mechanism used.
- R-A2RY0 keeps unconfirmed cleanup visibly failed.
- R-XJFA6 preserves the single-failure model.
- R-SNEXS keeps supervisor-private records within their existing migration rules.
- R-7NVTN — no new or broader startup cleanup, lock or ownership marker.
- R-S6GA7 — keep the work in the accepted supervisor operation.
- R-48XTJ — keep harness dispatch out of the shared decision.
- R-AZJV7 — retain process identity across asynchronous work.
- R-YNDD0 — keep structured diagnostic context.
- R-AC1JV — logging stays with the supervisor.
- R-0GZCQ — report Restart failure visibly even if recording cleanup also fails.
- R-X0VQ2 — retain process lifecycle diagnostics.
- R-DCCV6 — add no filesystem fault recovery.
- R-Y06B7 — the supervisor owns session state.
- R-RRTQ6 — keep a live direct turn across supervisor restarts.
- R-9BG71 — preserve destructive consent and the verified-leftover exception.
- R-CBH9A — Restart leaves shell tabs alone.
- R-VWAAM — preserve existing unscoped containment.
- R-M2CHK — keep the limit on what counts as unconfirmed.
- R-NKQG2 — preserve the ambiguous terminal disposition.
- R-0P9G7 — unfinished spawn is no clean refusal.
- R-BTB50 — retain the evidence of what may remain after spawn.
- R-9K9QQ — an unsafe socket directory never establishes absence.
- R-75ND8, R-2AHS7, R-TK73X, R-RS0C3, R-46B1R — Preserve conversation, consent, history and tabs.
- R-RRTQ6, R-0HQSX, R-NMG3V, R-KS6WW, R-BQ832 — Preserve direct runtime, transcript and availability semantics.
- R-SCDAF, R-YZJ61, R-RDTSP, R-4PGFK, R-JNRMR — Keep scope, launch identity, evidence and lock boundaries.
- R-SQ25T, R-RZ3CE, R-B1H60, R-SBF9G — Keep subsequent settlement and host retirement unchanged.
- R-HSF8C, R-D2PVJ — Preserve recorded launch kind and address on failure and restoration.
- R-QGMNC, R-ZS4XF, R-3PDFZ, R-S9BVK — Keep pending replacements separate from startup reclaim.
- R-DCQ1C, R-QNMRT, R-CKFZJ, R-JTD92, R-FYA95 — Preserve Delete's evidence, checks and scope of action.
- R-0P9G7, R-BTB50, R-K6QFQ, R-ESHTV, R-HQRVS, R-9K9QQ, R-NFG8B, R-BY6RJ — Preserve host identity, refusal and
  start-fencing checks.
- R-A2BX8, R-SNEXS, R-6TQQR, R-66XZH, R-906SP, R-57NB0, R-X6EM7, R-D5JYH — Keep host and running-session compatibility
  surfaces unchanged.

### Must change

In the same PR clarify the existing obligation in `crates/farhelm-supervisor/src/service/core/host_launch`. Both callers
already depend on its CONTRACT. Keep the ID and enforcement. These clarifications follow from the brief and R-TTSY5. No
expansion of startup cleanup or approval change.

#### R-9A5TQ, INTERNALS.md to CONTRACT.md

Current summary and detail, with enforcement unchanged.

> A Restart that finds its row deleted at confirmation sweeps the new agent's tree and ends both hosts; its error names
> unconfirmed cleanup, and a replacement scope it cannot confirm gone leaves a scope-cleanup obligation (detail).
>
> The replacement's host record can go once its host is confirmed ended and the tree was swept. If Restart cannot
> confirm that the replacement's recorded Linux scope is gone after losing its session row, it records the session ID
> and launch generation in `supervisor.db` as a pending scope cleanup and keeps the replacement's launch record with
> that obligation, for the startup retry (R-TTSY5).

Use this summary.

> A terminal Restart that finds its row deleted at confirmation sweeps the replacement's tree, ends both hosts and
> reports unconfirmed cleanup. For either kind of Restart, record pending cleanup only for a proven deletion with a
> recorded replacement Linux scope. A failed lookup proves no deletion. Given both conditions, record it if the
> process-tree sweep fails or, for terminals only, if uncertainty about the host or launcher prevents the sweep. Keep
> any replacement launch record with the obligation.

Use this detail under the existing heading.

> Record the session ID and replacement generation in `supervisor.db` for the startup retry (R-TTSY5). Keep any
> replacement launch record with the obligation. The record can go once the host is confirmed ended and the tree was
> swept.
>
> During a failed terminal start, a launcher that could still start a host makes an empty scope inconclusive. At
> terminal confirmation the sweep comes first, so a host that fails to end after a successful sweep adds no obligation.
> A directly integrated agent's failed start still gets a sweep even if the launcher could still start a host. A
> successful sweep in that case leaves the outcome ambiguous without adding an obligation (R-BQ832).

Keep both existing enforced_by tests. Keeping “any” record accommodates a failure before the record was written (e.g.
direct_agents.rs, HostSpawnFailure::Spec). No new record is required.

#### R-SQ6T4, INTERNALS.md

Current summary.

> When no terminal holds the recorded socket, a replacement host still answering there with exactly that session's agent
> tag at the recorded generation is shut down after its scope is swept, even if the sweep fails (a direct agent's
> replacement, through its own protocol, before the sweep); any other host is left alone.

Append to it.

> R-9A5TQ says when either kind of Restart leaves this obligation.

Current detail affected.

> A direct agent's failed Restart leaves the same obligation, with an agent host's launch record, only when its sweep of
> the new scope fails and its session was deleted meanwhile, as a terminal Restart does (R-9A5TQ).

Replace only that sentence.

> A direct agent's failed Restart leaves the obligation under R-9A5TQ, keeping any agent-host launch record.

Keep the remaining detail and enforcement, including the surviving session's next Restart or Delete. This preserves
R-BQ832 and R-BYFGV's references.

### Concerns

- R-3BX7G — no change to messages, protocol version, streams or stored launches.
- R-6D400 — no host wire, adoption, tag, snapshot, checkpoint or fixture change.
- R-RDJKN — no web, release site or feedback change.
- R-ZM4W8 — no change to what persists, its meaning or default. The same proven deletion and unresolved scope yield the
  same session and generation, under the same startup rules. Reassess before any actual drift fix that changes this.
- R-QMPWJ — no new rejection of old launches, path removal or dependency for running sessions across updates.
- R-C5698 — no installer, updater, Mac bundle, uninstall or publication change.
- No change to survival across helm, supervisor or desktop restart. No CLI or agent terminal change. No outbound
  connection, credential flow, trust decision or new destructive action. No per-harness or provider branch. No missing
  trigger.

## Release note

No release note needed.
