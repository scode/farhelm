# Test recovery after taking back two queued prompts

## Goal

**Check recovery after taking back two queued prompts.** Disconnect after the host has saved only the first removal,
then repeat with both saved. Compare the restored queue, what the user saw before the disconnect and when Farhelm warns
that a prompt may still be sent. Use the existing direct-agent recovery fixtures.

## Settled choices

The maintainer chose the two-removal case to tell which change survived a disconnect. A single removal already has
coverage. Limit this step to tests. The effort's exception for drift when sharing delivery rules doesn't apply here.

## Implementation outline and acceptance

One test PR. Reuse the existing synchronous core, queued-behind-a-question, viewer and checkpoint fixtures in
`crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs` beside
`a_retraction_reaches_viewers_once_a_checkpoint_holds_it` and `a_replacement_warns_about_an_unsaved_retraction`. Build
two distinct queued prompts and start with the published queue. Take back the newest by its current ID. Capture and
accept the checkpoint covering that removal, checking that the viewer gets only the first update at acceptance, with the
right removed ID and remaining queue. Take back the other by ID. Check that nothing from this removal is published
early. Compare two disconnect points, rebuilding from the last accepted checkpoint each time as when replacing a
disconnected runtime.

With only the first removal saved, the viewer still saw the other prompt waiting. Only that prompt returns, with one
warning that prompts taken back may still go and to check the queue. With both removals saved, the viewer saw both
removals in order and the restored queue is empty with no such warning. Observe actual viewer output and use the
existing warning path from the displaced core. Keep each checkpoint body, offset and input mark together. Exercise
`sync_viewers` with a subscriber and `warn_about_lost_input` on the replacement. Settle the fixture's original turn
input first. Check that the removals add no outbound agent input or pending range and never replay. Check IDs within one
attachment only. The old core is available to the replacement. A supervisor process restart would lose that evidence. No
new recovery engine, random generation, sleep or host timing, format change, production fix, ambiguous clears or
delivery refactor. Retain golden and async coverage. Report unexpected behavior without encoding a bug as expected.
Reassess whether these tests distinguish saved removals from those that can roll back, and stop here.

Also exercise the same boundary in the core by delaying acknowledgement of the first checkpoint until after the second
removal. This tests an older acknowledgement against newer work. This order is synthetic. The desktop waits for one
removal before sending the next. Check that neither update escapes while the second removal remains unsaved, both are
released in order once covered, and replacement at either saved position gives the same queue and warning outcomes as
above. Keep acceptance and acknowledgement together in these comparisons.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/two-prompt-retractions` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-two-prompt-retractions-watchdog.json` in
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
`plan/two-prompt-retractions/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work.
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

`efforts/direct-agent-recovery.md`

## Spec compliance

Use `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and `.agents/spec-compliance-review.md`,
"Repeating a review". Block for any unlisted change needing maintainer approval. Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected checks.

### Must honor

- R-ATSYP — use the host queue and retract the newest shown prompt in the ordinary case.
- R-7SXR6 — a pending permission question holds even a mid-turn prompt.
- R-650Q4 — a removal waits for checkpoint acceptance, is never replayed, and warrants a warning when lost on live
  replacement.
- R-HCKBW — retract by current ID, with no agent input or cancel, keeping accepted input order.
- R-ACCKR — keep queue order, full updates and fresh IDs on reconstruction.
- R-2G0T3 — preserve the pending permission request over the rebuild.
- R-S4ME6 — withhold prompt delivery while the question waits.
- R-ZE9PQ — track removals on the live attachment and start again from the rebuilt snapshot.
- R-05KGH — withhold publication while a user removal remains unsaved.
- R-QNCX4 — keep immediate, ordered checkpoint requests and the original coverage mark.
- R-KMFRF — distinguish rebuilding at the checkpoint from keeping the live state for a deferred read.
- R-AE47K — retain all checkpoint readers and golden adoption tests.
- R-FTVTY — leave the checkpoint encoding and decoding contracts intact.
- R-MG4R6 — keep the existing protocol-neutral input and event vocabulary.
- R-6A50T — use current IDs, whole-list live updates and restored snapshot state.
- R-02TNB — keep output offset and agent input byte position distinct.
- R-7ZG3F — later acceptance replaces the saved checkpoint even at equal offset.
- R-5V0X2 — stay within the current helm protocol.
- R-RRTQ6 — Preserve the running turn across supervisor connection loss.
- R-00SKY — Rebuild from the stored checkpoint and any journal tail.
- R-2EFTN — Keep input byte positions distinct from checkpoint coverage.
- R-D5JYH — Preserve the host protocol and its fixtures.
- R-A2BX8 — Keep older checkpoints usable across builds.
- R-A70GF — Keep desktop recovery separate from supervisor warning counts.

### Must change

None.

### Concerns

- R-3BX7G — No. No wire messages, version, stream changes or snapshot fixture edits.
- R-6D400 — No. Tests exercise existing adoption and checkpoint semantics with unchanged host frames and host behavior.
- R-RDJKN — No. No web, feedback or release-site work.
- R-ZM4W8 — No. No persistence, default, recovery or restart behavior changes.
- R-QMPWJ — No. No new requirements on live sessions or resumed conversations, paths or stored data.
- R-C5698 — No. No changes to install, update, uninstall, Mac bundle or release layout.
- Agent CLI or terminal — No. Synchronous fixture inputs stay inside the test.
- Outbound connections, credentials, trust, destructive actions — No. The existing permission question stays pending.
- Per-harness or provider branches — No. Existing fixtures only.

## Release note

No release note needed.
