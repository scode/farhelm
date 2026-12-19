# Fix the terminal test’s readiness race

## Goal

Fix the readiness race in the descendant PTY test. This is the terminal-host failure tracked under Deflake. Have a
separate process write the helper's PID to the readiness FIFO so the helper's stdout stays on the PTY throughout. Even
`echo $$ >&3` can temporarily redirect stdout. Keep the check at child exit and the check for output afterwards. Close
the Deflake entry and remove the test exclusion with the fix.

## Settled choices

The Immediate and Deflake entries cover the same failure in `the_exit_is_reported_while_a_descendant_holds_the_pty`.
Keep both checks at their current observation points. No product change.

## Implementation outline and acceptance

One test-only PR. In `crates/terminal-host/tests/host_lifecycle.rs` have a separate foreground child process publish the
long-lived helper's PID to both the PID file and readiness FIFO in order. Pass the PID as an argument, never substitute
the writer PID. The helper's stdout must remain on the PTY continuously, even around PID file writes. Preserve HUP
handling, FIFO coordination and cleanup. Keep the exit 4, live-helper and Linux fd 1 checks at child exit and the
post-exit PTY bytes. Verify narrowly under repetition, with no timing sleeps or weakened assertions. Close the matching
Deflake entry and exclusion in the same change, archive the open flake with dated reason and evidence. No product edits.

Set the HUP trap before publication. Put both redirections inside a foreground shell with the helper PID as a positional
argument. Finish the cleanup file before opening the FIFO so teardown can find the helper even if the writer blocks.
Reuse `KillByPidFile`, `make_fifo` and `release`. Preserve the platform split for later output. Follow
`deflake/AGENTS.md` for the exclusion and `.agents/test-evidence.md`, "FLAKES.md", for the archive. Remove both matching
TODOs.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/descendant-pty-readiness` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-descendant-pty-readiness-watchdog.json` in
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
`plan/descendant-pty-readiness/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work.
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

- `crates/terminal-host/SPEC.md`, "Child exit and end of output", "Reading", "Host messages (version 1)" — observe exit
  4 while the helper lives, then verify its later output on Linux, which also checks fd 1 at exit. Keep the macOS
  exception.
- `crates/terminal-host/SPEC.md`, "Change policy", R-66XZH, R-906SP — preserve all host and client behavior. Justify the
  crate change in the PR. Suggested wording — “Clients rely on getting the child's exit while a descendant still holds
  the PTY and, on Linux, receiving later output. The test helper could still have stdout redirected to the readiness
  FIFO when the test checked it. Only the fixture in this crate needs to change. The host already provides both
  guarantees.”
- R-ZKG1R — keep the real-PTY coverage and the crate's higher test bar. Use nextest process isolation or one thread
  under libtest.
- R-JDG82 — start the host in a separate process.
- R-3P6FJ, R-65S99 — keep the crate self-contained.
- R-WKWRY — keep all-target clippy clean.
- R-JZ3D1, R-AZJV7 — use the long-lived helper's PID for this run's cleanup only.
- R-6HKFY — repeat without overlapping harness commands in one checkout.
- `deflake/SPEC.md`, "Requirements" and `FLAKES.md` header — close and archive the original observation with a dated
  explanation, remove both TODOs and the matching exclusion together.

### Must change

None. The race is in the test's readiness signal.

### Concerns

- R-3BX7G — No changes to helm or supervisor messages, framing, greetings or streams.
- R-6D400 — No host wire, tag, adoption, replay or snapshot changes. The path triggered the host spec read.
- R-RDJKN — No changes to web requests, feedback or release content.
- R-ZM4W8 — No persisted product data, default or restart change. The PID file belongs to one test.
- R-QMPWJ — No session-held path or argument changes. The running-session path trigger is conservative.
- R-C5698 — No installer, updater, uninstall, Mac bundle or published layout change.
- Older and newer components or snapshot fixtures — No format or semantic change.
- Restart survival and running sessions after Update — No product lifetime change.
- Layout or release site — No deployment changes.
- Agent CLI or terminal — No agent sees the fixture's shell output.
- Connections, credentials, trust or destructive actions — No new product action. The guard still ends only the test's
  helper.
- Per-harness or per-provider dispatch — None.

## Release note

No release note needed.
