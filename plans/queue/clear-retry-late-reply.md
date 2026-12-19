# Test a late reply while a second `/clear` is pending

## Goal

**Test retrying `/clear` after a disconnect.** Have the first reply arrive while the user is waiting for the second
`/clear`. Check which conversation gets the next prompt, what warning the user sees and that the late reply can’t settle
the retry. Keep this step to tests.

## Settled choices

The maintainer chose this sequence after reviewing recovery of two queue removals. Test Farhelm’s built-in `/clear` with
an explicit second request. A lost connection alone need not end the first request. Lose enough output that the
supervisor gives up on its reply. No production fix is authorized. If the test exposes a real mismatch, keep the
evidence and block if it prevents delivery. Do not weaken the test.

## Implementation outline and acceptance

One test PR. Add one explicit synchronous regression by the existing clear recovery cases in
`crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`. Use the existing scripted core, checkpoint codec, output
and snapshot helpers. The current cases cover a late answer in isolation. A second pending request makes the request ID
matter.

1. Start idle with history in conversation A (`idle_with_history`). Issue a clear. Capture the actual `session/new` ID
   and byte range, take its pre-send checkpoint, model acceptance and handoff, then disconnect before the
   acknowledgment. Rebuild from that checkpoint using `from_checkpoint`. Model the host having accepted and written the
   entire request. Reconcile and account for lost input against the live predecessor in runtime order. No bytes of this
   request remain to resend.
2. Replay a gap that could have held the answer, finish the cut line and complete catch-up. Use consistent host output
   offsets. Check the restored snapshot still shows A’s history and the gap, with one warning that output was lost and
   the conversation continues without clearing. There was no lost input or unrecorded discard. The supervisor has ended
   the attempt.
3. Have the user retry with an empty queue. Check a distinct `session/new` ID starting at the first range’s end. Record,
   hand off and acknowledge it in order. Queue an identifiable prompt while waiting. Deliver a complete valid success
   for the first ID naming B through the normal stdout path. Establish that the line was consumed. Check that A, its
   history and the warning remain, the prompt is still visibly queued and held for the clear, and no prompt was offered.
   Checking only the final state could miss an early release.
4. Answer the retry’s own ID naming C. Only that reply releases the prompt. Check capture is withheld pending acceptance
   of the checkpoint holding the switch. Assign the next bytes at the second range’s end and follow normal write-ahead
   order. Once recorded, verify C, the empty queue and fresh transcript without A’s history or its gap warning. Parse
   the sole outgoing `session/prompt` and check its text and `params.sessionId` for C. Model its write and check nothing
   remains pending. Distinguish assigned bytes from delivery. Matching text alone proves neither destination nor
   uniqueness.

Run the new regression and adjacent recovery tests. Preserve existing golden and async publication coverage. No new
harness, timing waits, generated cases, protocol or checkpoint changes. Remove only this linked TODO with its assignment
and effort link. Report whether the test distinguishes a deliberate retry from duplicate delivery and what recovery
boundary, if any, warrants another explicit case. Stop here.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/clear-retry-late-reply` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-clear-retry-late-reply-watchdog.json` in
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
`plan/clear-retry-late-reply/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work.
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

- R-QHC43 — Require a new user request once the previous clear has ended.
- R-ATSYP — Later prompts follow the conversation the clear leaves.
- R-RRTQ6 — Keep the same agent running through the reconnect.
- R-VVYHG — Keep the gap visible in the old transcript.
- R-BWGME — Give up with a warning after possible answer loss, keep A until the retry opens C, and publish only a saved
  switch.
- R-650Q4 — Checkpoint before sending and never resend accepted bytes.
- R-AE47K — Keep the permanent checkpoint formats and adoption tests.
- R-2G0T3 — Read complete messages after the gap.
- R-GB1W8 — Exercise valid protocol replies.
- R-N0Z5E — Clearing an idle conversation leaves it idle while waiting.
- R-HCKBW — Keep the user's inputs in order.
- R-ACCKR — Hold a prompt submitted during the retry until that clear settles.
- R-ZE9PQ — Use the snapshot's actual queue and keep live-only changes out of history.
- R-A6JEC — Use a continuable session and address the next prompt to its new conversation.
- R-CGZ9J — Use the ACP protocol for capture.
- R-KMFRF — Restore from the host checkpoint before replay.
- R-K32D7 — Finish catch-up and withhold capture until the switch is saved.
- R-05KGH — Preserve existing viewer publication coverage.
- R-QNCX4 — Respect checkpoint acceptance order.
- R-FTVTY — Keep the frozen fields unchanged.
- R-CR9TC — Keep protocol-specific test knowledge out of production runtime decisions.
- R-02TNB — Distinguish output offsets from input byte positions.
- R-2EFTN — A disconnect loses the acknowledgement without cancelling accepted input.
- R-BEYC2 — Model accepted, written and output positions at the time of Info.
- R-7ZG3F — Model accepted checkpoints at valid offsets.
- R-00SKY — Replay checkpoint, gap and remaining tail in order.
- R-G7KCV — Lose a prefix of output after the checkpoint.
- R-119V8 — Use the existing viewer input for a new conversation.
- R-6A50T — Inspect held prompts separately from transcript events.
- R-5V0X2 — Use the current supervisor protocol only.
- R-QDBET — Stay with the existing Rust test.
- R-48XTJ — Add no per-harness branch to shared logic.
- R-WKWRY — Keep Clippy green.
- R-D5JYH — Preserve the host protocol and its golden fixtures.
- R-MG4R6 — Distinguish the output gap from its warning.
- R-SNEXS — Preserve the separate agent-host compatibility surface.

### Must change

None. This test exercises the existing rules.

### Concerns

All no. R-3BX7G and R-6D400 exercise the existing messages and host positions with no change to the wire or replay.
R-ZM4W8 and R-QMPWJ exercise existing recovery from a checkpoint without changing formats, fixtures, defaults, survival
across restart or compatibility with older sessions. R-RDJKN and R-C5698 have no site, feedback, release, installer,
bundle or update impact. No public interface, CLI, agent terminal, outbound connection, credential, trust, destructive
action or harness/provider branch changes. The scripted clear uses the existing command in a test.

## Release note

No release note needed.
