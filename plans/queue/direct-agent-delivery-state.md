# Distinguish retries from duplicate messages

## Goal

Make direct-agent message delivery states explicit. First cover recovery with multiple messages across a disconnect,
including one the host accepted but hasn't written and one it never accepted. Then replace the coupled flags and
optional position on `Intent` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs` with an enum. Keep checkpoint
coverage independent of delivery state. Preserve the wire and checkpoint formats.

## Settled choices

The maintainer permits a behavior change only for demonstrated drift in the exact rule being consolidated. Correct it
here in a focused fix PR with a regression test and evidence for the intended behavior. Existing spec and approval
requirements apply. Preserve everything else. Report unrelated bugs separately.

## Implementation outline and acceptance

### PR 1. Reproduce recovery deterministically

Use the synchronous fixtures in `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs` and `checkpoint/tests.rs`.
Restore multiple positioned messages. Respect one input in flight. For example, A was acknowledged, B accepted but
incompletely written, and C assigned but still unsent. Vary how much of B is written, including all of it with a lost
acknowledgement. A retires, B waits or retires without another offer. Only C needs reassignment and checkpoint
acceptance. After B drains, disconnect again with C offered. Contrast never accepted with written but unacknowledged.

Check byte ranges offered again, written to stdin and left pending. Identical text cannot prove duplication. Distinguish
an eligible candidate from permission to send. Keep the existing client drain gate. Cover live reconciliation and
distinguish it from rebuilding from a checkpoint.

### PR 2. Encode delivery separately from checkpoint coverage

Replace the coupled delivery fields on `Intent` with one private enum in `runtime.rs`. Distinguish unassigned, assigned,
sent awaiting acknowledgement on this connection and inherited awaiting host evidence. Carry the start on positioned
cases and the unwritten evidence on the inherited case. Use existing position and candidate logic across callers. Keep
checkpoint coverage independent. Preserve current wire bytes, checkpoint formats, queue and async publication order,
compatibility goldens and asynchronous tests. Leave host protocols alone.

Reassess whether these tests distinguish legitimate retry from duplicate delivery and expose the recovery boundaries.
Stop at the explicit cases and state change.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/direct-agent-delivery-state` after claiming. Follow `plans/.agents/outside-files.md`,
"Files outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the
whole log and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off.
Follow `plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any
later decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-direct-agent-delivery-state-watchdog.json`
in the executing checkout's parent directory outside the record. Reconcile an earlier fresh sampler first. Stop it via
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
`plan/direct-agent-delivery-state/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed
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

`efforts/direct-agent-recovery.md`

## Spec compliance

Use `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and `.agents/spec-compliance-review.md`,
"Repeating a review". Block for any unlisted change needing maintainer approval. Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected checks.

### Must honor

- R-650Q4 — Wait for a checkpoint covering the input and position. Retry only unaccepted bytes, wait on accepted
  unwritten input, retire written input and retain loss warnings.
- R-AE47K — Keep all checkpoint formats readable, current bytes stable and goldens intact.
- R-HADPJ — Leave unreadable state and its host alone.
- R-PS4ZX — Preserve bounds, backpressure and deferred reads.
- R-BWGME — Preserve evidence that lost output predates a clear request, and the switch's publication barrier.
- R-2G0T3 — Keep permissions and gap recovery, including dropped lines.
- R-N0Z5E — Preserve startup failure versus ordinary exit.
- R-8SQ2T — Preserve closed-output grace and errors.
- R-HCKBW — Keep attachment input ordering and retraction behavior.
- R-ACCKR — Keep the FIFO, fresh restored IDs and warnings for dropped prompts.
- R-ZE9PQ — Keep authoritative attach and live publication order.
- R-QNCX4 — Keep checkpoint order, cadence and acceptance before sending.
- R-FTVTY — Keep frozen fields and tolerant embedded stream parts.
- R-KMFRF — Reconcile from Info on adoption and same-core deferred re-read.
- R-4TAK1 — Close the runtime without stopping its host or requiring a final checkpoint.
- R-05KGH — Preserve consistent snapshots and viewer replacement.
- R-K32D7 — Keep catch-up and publication boundaries before capture.
- R-CR9TC — Keep delivery in the protocol-neutral runtime.
- R-02TNB — Count host-lifetime input positions separately from output offsets.
- R-BEYC2 — Use the same Info sample for input progress and output end.
- R-2EFTN — Preserve ordered delivery and drain gating, one outstanding input, and closed-stdin settlement.
- R-P9XSW — Allow unaccepted offers to vanish at disconnect or takeover.
- R-R745N — Preserve version 1 input framing.
- R-00SKY — Preserve checkpoint-first recovery and exact-sequence resume.
- R-7ZG3F — Keep acceptance and sequence distinct from delivery.
- R-G7KCV — Keep journal and gap semantics.
- R-44FSA — Keep message and checkpoint bounds.
- R-D5JYH — Retain interoperability with all shipped hosts.
- R-6Z86Z — Preserve the agent host's separate input semantics.
- R-6JZWR — Preserve takeover.
- R-K6QFQ — Keep a single owning connection.
- R-RRTQ6 — Continue turns through a disconnect or supervisor restart.
- R-VVYHG — Retain bounded history and gap notices.
- R-ATSYP — Preserve prompt ordering and queue recovery.
- R-QHC43 — Never guess at repeating a clear.
- R-5519D — Do not interrupt sessions on supervisor restart.
- R-4EKRW — Preserve reattachment.
- R-X1JQC — Keep sessions independent of clients and helm.
- R-7J8AC — Permit no new ordinary runtime data loss.
- R-W79B6 — Surface any newly proposed risk of state loss.
- R-A2BX8 — Accept checkpoints from older running sessions.
- R-SNEXS — Respect the host's permanent protocol and journal.
- R-6TQQR — Check changes against the running-session surface.
- R-48XTJ — Keep harness-specific decisions out of shared code.
- R-S6GA7 — Keep accepted work server-owned.
- R-Y06B7 — Keep the supervisor responsible for its agent hosts.
- R-GQR9N — Preserve client independence.
- R-0GZCQ — Keep actionable failure notices.
- R-BHMV9 — Preserve relied-on wire behavior.
- R-8F135 — Keep the helm and supervisor separated by the wire.
- R-D5JYH, R-WBBN6, R-44FSA, R-SNEXS — preserve shipped host framing, bounds, meanings and golden fixtures.
- R-6A50T, R-119V8, R-A70GF — preserve snapshot identity and ordering, clear input and GUI settlement without resending.

### Must change

PR 2 corrects stale detail in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-1PMHJ, to match R-650Q4,
R-P9XSW and R-2EFTN. The brief explicitly allows retry of unaccepted input. No changed obligation or separate approval.

Current

> the adopted runtime resumes from the host's checkpoint (R-650Q4), so nothing the first supervisor sent is sent again.

Proposed

> the adopted runtime resumes from the host's checkpoint (R-650Q4), so it retries only input the host never accepted.

Keep summary, remaining detail, enforcement and history unchanged.

### Concerns

- R-3BX7G — No. No change to what helm and supervisor exchange.
- R-6D400 — No cross-build change. Host input, adoption and checkpoint rules were inspected because the code relies on
  them. The host-wire trigger already routes them.
- R-RDJKN — No website or fetch change.
- R-ZM4W8 — No changed persistence, default or survival promise.
- R-QMPWJ — No old input, checkpoint or path becomes unusable. The running-sessions trigger covers the permanent
  formats.
- R-C5698 — No distribution, installation or updater change.
- Other versions and fixtures — No. Retain existing wire bytes and goldens.
- Restarts and running sessions — No change. In-memory delivery state is reconstructed from existing evidence.
- Installer, Mac or release site — No affected path or action.
- CLI and terminal — No changed command, terminal or agent-visible input.
- Outbound connections, credentials, trust, destruction — None added. Permission answers keep the same delivery
  semantics.
- Harness and provider branches — None. The enum represents delivery.

## Release note

No release note needed.
