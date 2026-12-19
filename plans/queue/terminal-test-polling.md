# Share the terminal tests’ polling helper

## Goal

Reuse the terminal-host tests' polling helper. In `crates/farhelm/tests/`, use `terminal_host_support::eventually` in
place of the copies in `terminal_host_stop.rs`, `terminal_host_spawn.rs` and `terminal_host_client.rs`. Keep the
existing conditions, timeouts and polling intervals.

## Settled choices

One test-only change. Preserve timing, diagnostics and process teardown.

## Implementation outline and acceptance

One tests-only PR. Remove three local eventually copies and import the existing helper in terminal_host_support, adding
the module declaration where needed. Keep all predicates, failure diagnostics, 10 s timeout, 20 ms poll, ordering,
teardown, other waits and test names. Clean up only imports and constants made redundant. Compile and run all three
targets and check warnings for modules compiled in additional test binaries. No changes to product or wider test
abstraction.

Only spawn and client need a new module declaration. Keep the separate WAIT, Duration and Instant imports where the
remaining waits use them. Preserve predicate evaluation before checking the deadline, including the different process
liveness predicates. Keep the async polls and immediate exit checks separate. Use nextest process isolation for the
zombie checks.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/terminal-test-polling` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-terminal-test-polling-watchdog.json` in the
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
`plan/terminal-test-polling/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work.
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

- R-JZ3D1, R-AZJV7 — Keep pid checks and cleanup within the owning test run.
- R-TPVZ8 — Preserve integration coverage using real hosts.
- R-B7SE2 — Keep owned-run cleanup and retention of unconfirmed runs covered.
- R-WKWRY — Keep Clippy clean across test targets.
- R-TSAJ6 — Preserve the environment separation check.
- R-ESHTV, R-HQRVS — Preserve refusal timing and live-process evidence.
- R-J8B55, R-BY6RJ, R-B2T5W, R-W4Y7P — Keep verified fallback and refusal under an alternate path spelling covered.
- R-0XTY9 — Preserve the no-resend check.
- R-MF7C8 — Preserve the stale socket removal check.
- R-YQ6Q2, R-SCC4F, R-ZRHFN, R-Y439T, R-MAH6H — Keep the two host kinds and confirmation at successful command return
  covered.
- R-YMW5B, R-QKWRB and `crates/terminal-host/SPEC.md`, “Ending” — Distinguish host termination from its child's later
  exit.

### Must change

None. All four helpers have the same polling contract.

### Concerns

- R-3BX7G — No helm or supervisor wire or stored launch changes.
- R-6D400 — No host wire, tags, adoption, snapshots, checkpoints or golden changes. The support path triggers review
  because it also contains raw agent-host setup. The poll has no such role.
- R-RDJKN — No web endpoint or release-site changes.
- R-ZM4W8 — No restart behavior, persisted data or defaults change.
- R-QMPWJ — No running-session path, value or resumed conversation changes.
- R-C5698 — No installer, updater, uninstall, bundle or published layout change.
- Older or newer component visibility — No format, fixture or field change.
- Restart or update survival — No persistent or process lifecycle change.
- Layout or release site — No packaging change.
- Agent CLI or terminal — No command or output change.
- Outbound connection, credentials, trust or destructive action — No new action. Existing guards keep the same teardown.
- Harness or provider branch — No dispatch changes.

## Release note

No release note needed.
