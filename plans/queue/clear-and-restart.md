# Keep the right conversation through clear and Restart

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/clear-and-restart` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Keep the new conversation after reconnecting and protect prompts waiting during a clear.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

Requires `agent-run-cleanup` on main before execution. Build on the work that landed.

## Stack in execution order

### PR 01 — Keep the new conversation after reconnecting

`trailing-clear-reconnect-reverts.md` · Implementation and regression coverage

After a direct agent shows a fresh conversation, later prompts and Restart can use the old one indefinitely. Confirmed
if the link breaks before the next save and subsequent output pushes the answer out of the host journal. Replay then
treats the clear as unfinished and republishes the old ID. R-BWGME covers a missing answer. R-BPTZ2 covers a brief
overlap.

Make sure Farhelm can recover the new conversation before showing that clearing succeeded.

**Acceptance criteria**

Make the new ID recoverable before showing success or prevent rollback to the older ID. Test journal eviction and
subsequent prompts and Restart under R-QHC43.

**Approach**

Use the current checkpoint and journal recovery mechanism to prevent an acknowledged clear rolling back.

Require acceptance of the recoverable checkpoint before exposing success to viewers and Restart. Merely scheduling a
write sooner cannot close the gap.

Start with `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `crates/farhelm-supervisor/src/direct_agent/acp.rs`,
`crates/agent-host/CONTRACT.md`, `CONTRACT/agent-integration.md`, `CONTRACT/sessions-restart.md`.

### PR 02 — Which conversation Restart uses

`trailing-clear-during-restart.md` · Specification only

If a direct agent finishes clearing while Restart detaches the viewer, Restart can continue the previous conversation.
Confirmed timing window. Restart checks the conversation and transcript together before detaching. A changed stored ID
stops relaunch, but a later switch can miss storage. R-K32D7 and R-BQ832 support this cutoff. R-BPTZ2 allows a brief
overlap without explaining why.

Keep that cutoff and document it. A change already visible when Restart makes its choice must still count.

**Acceptance criteria**

Clarify R-BPTZ2 and R-BQ832. Accept the matched pair at the decision because it is consistent. Keep refusing mismatches
already visible then.

**Approach**

Document the existing decision point for the matching conversation pair. Clarify the cutoff only. Preserve later durable
mismatch refusals.

Start with `crates/farhelm-supervisor/src/direct_agent/runtime.rs`,
`crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `CONTRACT/agent-integration.md`,
`CONTRACT/sessions-restart.md`, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`.

### PR 03 — Protect waiting prompts during Restart

`trailing-clear-restart-held-prompts.md` · Implementation and regression coverage

A direct agent can show a prompt as queued during setup after /clear, then lose it on Restart. Confirmed. Setup reads
Idle. A snapshot listing the held prompt settles the desktop send under R-A70GF. Restart carries only transcript
history, which lacks that prompt. R-650Q4 describes dropping unwritten input. R-BWGME promises held delivery except on
another clear or failure.

Refuse Restart while those prompts are waiting. Let you retry once they’ve gone through.

**Acceptance criteria**

Specify in R-BQ832 and R-BWGME that Restart refuses while setup holds prompts. Check before detaching so users can retry
after delivery without silently transferring work to another run.

**Approach**

Reuse Restart preflight to refuse while setup still holds prompts. Check held work where Restart takes control of the
run. Preserve the existing cutoff for a matched transcript.

Keep decision-time conversation matching separate from final stop consent and prompt checks. No launch settlement gap
may admit new work between final consent and stopping input.

Check at preflight and again at the serialized decision before detachment. A clear may still look idle.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- Add destructive-consent to the supervisor direct_agent manifest when changing direct run admission and refusal.

Start with `crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, `crates/gui/farhelm-gui/src/direct_agent/view.rs`,
`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`,
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`.

Reuse the work from `agent-run-cleanup` (Protect work that starts during Restart) and PR 02 and PR 01.

### PR 04 — Keep delivery warnings after clearing

`trailing-clear-replay-lost-prompt.md` · Implementation and regression coverage

A direct agent can lose a later queued prompt on disconnect and show no warning after /clear succeeds during recovery.
Confirmed. The desktop can have shown a queued prompt that the last checkpoint lacks. Replay resets the transcript and
repeats only the discard warning. R-650Q4 in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md requires “each lost
message or queued prompt gets a warning.”

**Acceptance criteria**

Apply the existing discard warning handling to each missing prompt so its warning survives replay in the fresh snapshot.
Test that case without resending.

**Approach**

Carry forward per-prompt loss notices through the same snapshot reset that keeps discard notices. Keep the individual
missing-message warnings across replay without restoring discarded work.

Start with `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `crates/gui/farhelm-gui/src/direct_agent/view.rs`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, `crates/farhelm-helm/src/agent_requests.rs`,
`CONTRACT/agent-integration.md`, `CONTRACT/agent-cli-core.md`.

Reuse the work from PR 03.

### Validation

For each code change, verify the reported failure and a neighboring valid action with focused regression coverage. Reuse
existing tests where they demonstrate the behavior. The paths above identify evidence, not mandatory edits. Choose
checks per root AGENTS.md, “Tests and validation”, `.agents/validation.md` and `.agents/test-evidence.md`.

For specification-only outcomes, change only the specification and outcome bookkeeping. Check wording against the
existing implementation and related rules. Verify formatting and run `python3 -B scripts/spec-for check`. Skip runtime
tests for these PRs. Block if the decision would require a behavior change.

## Scope changes and blocking

For every code fix in this stack, if execution reveals significant complexity the plan didn’t anticipate, block this
plan through `queue block`. Name the affected outcome, the requirement causing the complexity, why the simpler approach
fails and what decision is needed. Continue the drain with other eligible plans. Judge actual complexity. There is no
line-count gate.

Work unattended. Decide routine forks within the agreed scope and log them. Remove unnecessary machinery. A material
expansion, waived guarantee, missing required behavior or decision reserved for the maintainer without an agreed
fallback goes through step 10 of `plans/.agents/executing.md`. Push consistent work under step 9. Explain the tradeoff,
get the required cold read, push the records, use `queue block clear-and-restart --claim <id> --question <file>` and
close under step 12. In a drain, continue with other eligible plans. Never ask in conversation, even to offer optional
work. Put things to know and possible follow-ups in the report. A review or log entry cannot authorize a change. If
scope shrinks, remove the excluded work and its gates.

Before substantial departures or another round of repeated repairs, use a fresh reviewer at your model and effort. Name
a private findings file and supply the request, decisions, outline, diff, proposed change, reason and rejected simpler
alternative. Reuse an existing independent review when it answers this question. Reassess necessity before implementing,
decide close calls within scope after review and apply the blocking rules above. Give the reviewer this charter.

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

## Execution and review

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active and the
conflict is unresolved, use the block procedure. Never delegate implementation to a weaker model or lower effort.
Consider same-model, same-effort agents for independent work when useful, with separate workspaces for conflicting
writers. Keep assignments within the outline. Have agents return unapproved mechanisms unimplemented with evidence,
checks and gaps. You own integration and PRs. The resume check, specification reviews and cold reads in
`plans/AGENTS.md`, “Sub-agents this file requires”, remain mandatory and exempt from delegation limits. Use native
agents where available and `scode-harness-shellout` for unavailable model types.

Immediately after resume and before delegation start a fresh resource watchdog for this run. Resolve the
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-clear-and-restart-watchdog.json` in the
executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and status
location and keep them in handoffs. Reconcile an earlier fresh heartbeat by stopping the recorded monitors through their
handles or the verified sampler pid before starting yours. Ignore other sessions' callbacks.

Prove delivery each session on throwaway status files in scratch using the same mechanism and `--interval 5`. Check for
ALERT with `--synthetic-alert`, exit on killing your test sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the trials. For the run use 60 seconds. Start
`watchdog observe --status <file>` before `watchdog sample --status <file>`, passing the sampler a separate `--path` for
checkout root, home, system temp, status directory and scratch. Restart with any additional build directories or
worktrees on other filesystems. Use default alerts for disk below 5 GiB (a quarter on disks smaller than 20 GiB) or
below both 10% and 20 GiB, and memory including cgroups below both 10% and 4 GiB. Expect one alert, another for each
further quarter lost and one on recovery.

In Claude Code use paired 30-minute Monitors. Treat output as notifications, rearm both on expiry or restart, observer
first, and check. An exit is a failure. In interactive Codex use separate `skillette-codex-wake-on-exit` runs with
`--exit-on-event` on the observer. Callbacks arrive at turn ends. Acknowledge observer exit 10 and rearm. On STALE also
stop your sampler by its wake-on-exit handle, inspect its output for missed alerts and restart. Check after arming.
Without working delivery, including noninteractive Codex, log the limitation and use a background sampler with explicit
checks. Never poll on a timer or rely on exit to relay intermediate events.

Run `watchdog check --status <file>` before launches and at natural boundaries including handoffs and after rearming. On
ALERT, WORSE or shortage pause launches, reclaim owned finished workspaces and caches, wait for or halt the responsible
owned work, and resume only on a passing check. Recheck RECOVERED and FRESH. On STALE, ERROR, monitor exit, missing Deno
or failed check pause launches until restored and checked. Stop a hung sampler before replacing it. Log unresolved
shortages or repeated startup or source failures as blockers, defer further retries to the next boundary and use the
executor's inability-to-continue procedure as applicable. Stop your own monitors by their recorded handles on close.

Use `jjstack` for one linear stack on `main@origin`, resuming only this plan’s own open work under step 6. Give each
outcome one commit and one draft PR. Use `plan/clear-and-restart/<nn>-<short-name>` with the two-digit number below and
base each PR on the preceding bookmark. Restructure corrections in the affected commit, including on resume. Follow root
AGENTS.md for commits, changelog fragments, documentation and validation, and step 8 for the release note. In each
outcome’s own PR remove the finding and its index line, move the outcome to the end of the archive with final Execution,
change ID and bookmark, then amend it with the PR URL. Follow the queue lifecycle. Never edit the plans directory, mark
ready or merge. Before each push verify the claim and push records under step 9.

Require Opus 5.5 at high effort for each PR’s independent review. Start the reviewer with no prior context. Give the
reviewer the checkout root, commit range or bookmark, goal and criteria, a private findings file and this charter.
Review correctness, bugs, missed cases, broken invariants, compliance with acceptance criteria, design fit,
simplifications and idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write
only findings and touch no version-control state. Address findings before moving to the next PR. The goal is met when
all drafts are open, every PR has passed review and validation, and the stack delivers all outcomes and satisfies the
latest Decisions. Include the outcome-to-PR mapping in the report. Delivery and close follow under steps 11 and 12.

## Spec compliance

Run `scripts/spec-for` for actual paths and affected parts and read all required material. Run the independent review in
`.agents/spec-compliance-review.md` before each PR’s first push carrying a spec edit and on the whole stack before
delivery under steps 8 and 11. Fix findings and repeat as required. Never deliver on incomplete coverage. Block on any
unlisted change needing approval, quoting the current and proposed rule.

### Must honor

Numbers refer to the PRs above. Apply each requirement to its listed steps, including amendments made earlier in this
stack.

- 01, 03, 04 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful. Preserve the narrow
  local log-only exception.
- All · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the designated owners.
- 01, 03 · R-S6GA7 — Accepted mutations remain server-owned through client loss. Unsent prompts are distinct from
  accepted work.
- 01 · R-RVEBF — Update materialized database representations together in one transaction.
- All · R-Y06B7 — The supervisor owns the session, terminals and direct-agent host. Client and helm loss leave the
  session intact.
- 01, 02, 03 · R-VVQ91 — Session metadata including captured conversation identity lives durably with its supervisor.
- 01, 04 · R-X0VQ2 — Preserve diagnostics for process lifecycle, reconnection and resume.
- 01, 02, 03 · R-1QASV — Maintain the common agent and REST operation and shared refusal vocabulary.
- 01, 02, 03 · R-EA1D2 — Do not persist or replay a one-time initial prompt as part of the launch.
- 01, 02, 03 · R-B9YFG — The supervisor revalidates resume eligibility and runs only the stored launch.
- 01 · R-7NVTN — Reuse current recovery and approved cleanup without new startup sweeps or inter-process ownership
  machinery.
- 01, 03, 04 · R-X79PX — Credit actual prompt, answer, cancellation and clear input to the correct session. Mode and
  setting changes alone do not clear blocked.
- All · R-B9WN9 — Keep structured prompts and permission handling on the direct-agent surface.
- 01 · R-F9K19 — Evaluate the actual current restart offer, including a direct run known unable to resume.
- 01, 02 · R-NNE7T — Keep the capture claim separate from lifecycle serialization.
- 01 · R-JR4XM — Never seed capture from request data.
- 01, 04 · R-A2BX8 — Keep old direct checkpoints readable under their permanent compatibility contract.
- 01, 04 · R-5519D — A supervisor restart must leave running sessions intact.
- 01, 04 · R-4EKRW — Reattach intact sessions when the supervisor returns.
- 01, 04 · R-7J8AC — Do not lose ordinary persisted data as a side effect of a compatibility change.
- 01, 02, 03 · R-75ND8 — Preserve the session's conversation under existing exceptions.
- 01, 02, 03 · R-3XDE5 — Restart requires a resumable target under the existing exceptions.
- 01, 03 · R-BPTZ2 — Keep the brief conversation overlap separate from consent, held input and durable identity checks.
- 01, 02 · R-Q6EV7 — A long-term loss of conversation tracking is outside the brief overlap.
- 01, 02 · R-3VMY2 — Resume exactly the session's captured conversation under existing exceptions.
- 01, 02 · R-H4XZZ — Only accepted reports establish a conversation.
- 01, 02 · R-JB9SF — Ordinary Restart targets the session's own conversation.
- 01, 02 · R-8G7M0 — Preserve the final comparison against a racing durable report.
- 01 · R-GQR9N — Client or helm loss does not end the session. Preserve the single-UI model.
- 01 · R-CZJE4 — Keep ordinary failures local to the affected host or session.
- 01, 03 · R-N7GHQ — Do not stall terminals, status, listing, host removal or other hosts behind slow work.
- 01 · R-MQYER — Hint actual listed changes, including offer, status and lifecycle updates.
- 01, 03, 04 · R-CR9TC — Keep vendor choices in the adapter, protocol decisions in the driver and host lifecycle in the
  runtime.
- 01, 02, 03 · R-A6JEC — Named starts and Restarts continue via supported protocol resume or load, never fall back to
  fresh. Guarded precedes other settings. A clear carries the applicable model and effort.
- 01, 03 · R-3CZP5 — Require valid Guarded evidence through setup. Refuse work after failure. Preserve the run's
  observed unrestricted switch subject to supervisor restart rules.
- 01, 03 · R-N0Z5E — Use runtime status. A failed direct run stays Error even after exit, an unfinished clear stays
  Idle, and an unadopted run is Unknown.
- 01, 03, 04 · R-AE47K — Read and adopt all older checkpoint formats. A frozen body change needs a new number and
  permanent golden fixtures beside the old ones.
- 01, 03, 04 · R-HADPJ — An unreadable checkpoint leaves the host untouched. An unreadable event yields a notice without
  losing the other events.
- 01, 03, 04 · R-FTVTY — Keep runtime and driver fields frozen and strict. Read embedded stream content tolerantly where
  specified.
- 01, 03, 04 · R-PS4ZX — Fit a 12 MiB checkpoint in the 16 MiB slot. Bound all producers of pending input by count and
  bytes, preserving held-prompt and reply room. Shed bounded history first.
- 01, 03, 04 · R-650Q4 — Checkpoint input positions before sending. Retry only provably unaccepted bytes. Warn for each
  missing input and never replay a discard on a guess.
- 01, 04 · R-2G0T3 — Answer the displayed option only. Preserve whole pending asks across recovery within eight requests
  and 256 KiB encoded. Withdraw on gaps with notice, retaining the first whole post-gap line.
- 01, 03, 04 · R-ZE9PQ — Use coherent snapshot then live events, correct phase ordering and reattach on replacement.
  Never trim pending asks or held prompts to fit a snapshot.
- 01, 03, 04 · R-S4ME6 — Release held prompts in order only when eligible. Respect permission, cancel and clear holds.
  Preserve running tools across a mid-turn prompt and ignore the old answer.
- 01 · R-KMFRF — Validate Info, host role, session, permissible generation and a real checkpoint. A definitive rollback
  can retain an older host.
- 01, 03, 04 · R-QNCX4 — Maintain checkpoint order, immediate input checkpoint requests and existing cadence. Keep
  encoding off async workers.
- 01, 03, 04 · R-05KGH — Take snapshot and receiver together. Re-adoption or transcript replacement ends old receivers,
  including the required clear and discard cases.
- 01 · R-BQ832 — Preserve matched restart target and carried transcript, refusal on uncertainty, settlement of all
  unheld launches before replacement, rollback behavior and surviving tabs.
- 01, 02, 03 · R-K32D7 — Commit conversation under the generation and capture claims. Wait for outstanding capture at
  Restart, suppress stale identity during replay and preserve the no-continuation exception.
- 01 · R-4TAK1 — Close runtimes on orderly supervisor stop, including late publications, without ending agent hosts.
- 01, 03 · R-NDD3T — A direct protocol Error may coexist with a live process. Do not infer exit or the user's
  authorization to end a replacement.
- 01 · R-2FVZK — Recover direct-agent status from checkpoint and journal, not screen samples.
- 01 · R-0STE1 — Keep readiness tied to this run's actual setup and expose failed setup.
- 01, 04 · R-RRTQ6 — A supervisor restart does not interrupt a live turn.
- 01, 04 · R-VVYHG — Keep the transcript bounded in memory and show gaps.
- 01, 04 · R-RSRBF — Reconnect replays the bounded direct transcript.
- All · R-ATSYP — Keep prompt order, startup waiting, the harness-specific mid-turn rule and the existing clear and
  uncertain-send boundaries.
- All · R-QHC43 — Keep menu, command and clear semantics. A dispatched built-in clear discards locally, a processed one
  discards at the host, and each reports its own counts. Retain chips and do not resend on a guess.
- 01, 03, 04 · R-D5JYH — Preserve all shipped agent-host wire, journal and process guarantees and golden fixtures. Use
  the existing host.
- 01, 04 · R-G7KCV — A bounded host journal may trim unread output. Recognize gaps and preserve accepted checkpoints.
- 01, 04 · R-7ZG3F — A checkpoint is committed only on acceptance and identified by its sequence, even at repeated
  offsets.
- 01, 04 · R-00SKY — Adopt by Info then Read at checkpoint offset, processing retained output and any gap.
- 01, 03, 04 · R-2EFTN — Accepted input survives disconnect. Reconcile accepted and written positions before any retry
  and keep reading control traffic under backpressure.
- 01, 04 · R-44FSA — Stay within the host's fixed ceilings including the 16 MiB checkpoint and 1 MiB Input bounds.
- All · R-MG4R6 — Keep stream fields vendor-neutral, phase distinct from activity and the Restart separator unchanged.
- All · R-6A50T — Begin each attach with one bounded snapshot. Keep phase, pending permissions, held prompts, prompt and
  turn adjacency, and load-replay distinctions.
- 01, 03, 04 · R-7KWMV — Keep output at most 1 MiB, input 64 KiB and each encoded prompt 60 KiB at both ends.
- All · R-119V8 — Only dispatching the built-in sends the fieldless new-conversation request. Preserve held-prompt
  discard semantics.
- 01, 04 · R-48NJ4 — Enforce a single initial snapshot, retaining existing protocol-fault handling.
- 01, 03, 04 · R-A70GF — Never resend. Settle a cut-off send from the snapshot, preserve the clear-related uncertainty
  exception and name the first unsent prompt on failure.
- 01, 03, 04 · R-89Q4W — Keep FIFO sending gated by a live usable attachment, agent readiness, pending asks, held sends,
  turn eligibility and one outstanding prompt.
- 01, 03, 04 · R-F20D9 — Keep drawer bodies capped at 12 lines with the hidden count. Preserve queue states and separate
  discard, delivery and upload notices.
- 01 · R-Q76YA — Preserve follow mode, reader position and the new-line count across folds, trims and reconnects.
- 01 · R-CWTPV — Keep the whole accepted operation on the server task across waits.
- 01, 03 · R-D81RN — Treat the helm's session projection as a cache. The supervisor owns live state.
- 01 · R-K6TGZ — Preserve adoption of existing sessions through supervisor replacement after an app update.
- 01 · R-HCKBW — Keep attachment ownership through input delivery. At most one protocol cancel per turn.
- 01, 03 · R-TK73X — Keep the matching transcript or the agent's own replay on Restart.
- 01, 02 · R-0ASFV — Never silently substitute or make valid Resume fresh.
- 01, 02 · R-CMP9H — Keep capture provenance on ordinary resume.
- 01, 02, 03 · R-8J5JV — Refuse missing resume eligibility before stopping, subject to named restart rules.
- 01, 04 · R-BHMV9 — Gate incompatible supervisor wire or relied-on behavior changes, including load-bearing optional
  fields.
- 01, 03, 04 · R-77XBE — Check identifiers and bounds at decode. Do not trust persisted display strings.
- 01 · R-4DZA6 — Keep relay frames intact and within attachment limits.
- 01 · R-1RGP7 — Use existing stream backpressure. Never silently discard agent events.
- 01 · R-G31KT — Retain pause and resume or require a fresh snapshot when a viewer falls too far behind.
- 01, 02, 03 · R-8570K — Restart replaces only the main host and preserves tabs.
- 01, 02, 03 · R-VE4WN — Revalidate Restart with before destructive work.
- 01, 02, 03 · R-C0AHZ — Restore a previous launch only on definitive relaunch failure.
- 01, 02 · R-RG0ME — Keep named Restart's exceptions narrow.
- 01, 02, 03 · R-X4A5H — Use protocol reports for direct capture.
- 01 · R-62WE3 — A new variant or non-additive wire change needs a distinct protocol once shipped.
- 01 · R-GHG95 — Treat an optional wire addition as additive only if ignoring it is harmless.
- 01 · R-AF6SM — Fail incompatible supervisor connections before transfer.
- 01, 03, 04 · R-GB1W8 — Warn once on unhandled updates and refuse unsupported requests within the existing bounds.
- 01, 02 · R-JE2Q9 — Only the protocol carries the selector and the first prompt.
- 01, 02 · R-CGZ9J — Use protocol permission, capture and resume evidence.
- 02 · R-TK73X — Carry the previous transcript with a separator or use the agent's own replay instead.
- 02 · R-BWGME — Only a genuine ready-run clear discards held prompts, even on refused opening. Keep counts, preserve
  later work and never repeat the initial prompt. Reset history only for a valid new conversation.
- 02 · R-Q543M — Read the stored resolved launch for later operations and preserve its meaning.
- 02, 03 · R-CWSC0 — Direct agents resume by protocol, with no resume command or CLI placeholder.
- 02, 03 · R-F9K19 — Use the current captured conversation and the live run's ability to resume it.
- 02 · R-Y07XH — Do not engineer away the accepted brief overlap.
- 02, 03 · R-A2BX8 — New supervisors must continue to accept everything handed to running sessions.
- 02 · R-CRBR1 — Require stop authority for a working agent and a resumable target.
- 02 · R-K9R36 — Pass explicit consent through unchanged.
- 02 · R-3CZP5 — Require Guarded before the first turn, including after clear. Keep genuine YOLO observations for the
  run.
- 02 · R-AE47K — Read every previous checkpoint version and test adoption of permanent golden blobs. Add fixtures beside
  the originals for a new format.
- 02, 03 · R-2FVZK — Restore direct status from checkpoint and journal after restart.
- 02, 03 · R-4ANQM — Check current work status for stop consent.
- 02, 04 · R-N0Z5E — Use direct runtime status, preserving Unknown before adoption and Error for failed protocol setup.
- 02 · R-HADPJ — An unreadable checkpoint leaves the host untouched and status Unknown. Do not infer permission from
  missing details.
- 02 · R-PS4ZX — Bound the encoded checkpoint and every producer of pending input. Shed bounded oldest transcript
  evidence first without losing accepted input.
- 02 · R-650Q4 — Checkpoint input positions before dispatch, resend only what the host never accepted, and preserve
  per-input uncertainty and loss notices.
- 02 · R-S4ME6 — Keep pending permission and cancellation holds. Preserve carried tools on mid-turn delivery and ignore
  stale turn replies.
- 02, 03 · R-2G0T3 — Keep requests whole in snapshots and preserve gap handling. Cancel overflow beyond eight or 256 KiB
  encoded with a warning.
- 02, 03 · R-PHAQ3 — Publish Restart with and answer from the replacement launch and snapshot.
- 02 · R-RZ3CE — Settle starts after consent and before stop. When no host is held, settle every record.
- 02 · R-BB0YW — Recheck working consent immediately before stop, after settlement.
- 03 · R-NNPK9 — Restart and Replace stay in the source sandbox.
- 03 · R-6P0SX — Keep the full displayed target through waiting cards and confirmations.
- 03 · R-KC3RE — Keep agent approval and launch-only YOLO checks around the shared operation.
- 03 · R-MBTTZ — Do not label a lost or malformed mutation result as a retry-safe refusal.
- 03 · R-CRBR1 — A working target needs explicit stop permission. Keep restart preflight distinct from that permission.
- 03 · R-RZ3CE — Check consent, settle unheld starts and refuse uncertainty before stopping the old run.
- 03 · R-BB0YW — Repeat work consent after settlement immediately before stopping the old run.
- 03 · R-J75PP — Detach the viewer at accepted handoff before the old runtime closes.
- 03 · R-ZHVGQ — Use the agent's own working status for consent, respecting skipped confirmations.
- 03 · R-2AHS7 — Refuse newly working runs lacking consent before stopping.
- 03 · R-RG0ME — Named Restart with still checks stop permission and lifecycle.
- 03 · R-EMX7P — Management requests on one host may queue behind each other.
- 03 · R-R9RPJ — Keep attachment and terminal I/O off long management waits.
- 03 · R-1QVQG — Do not serialize list or status behind the lifecycle operation.
- 03 · R-NX4XQ — Only brief bounded local work may hold shared terminal locks.
- 03 · R-T7TZV — Never hold terminal traffic across cleanup grace periods or other long work.
- 03 · R-F7JYD — A long wait on a healthy host cannot block another session's input or output.
- 03 · R-HCKBW — Hold attachment ownership through input. Cancel acts once per current turn, safely doing nothing if
  none is open.
- 03 · R-BDDCN — Apply launch error, failed protocol, Stop and exit precedence to the published run. Clearing stays
  Idle.
- 03 · R-FYHV7 — Failures or partial lifecycle results stay with the source across selection changes.
- 03 · R-6S5D7 — Restart with needs consent for a working agent.
- 03 · R-19H3A — Validate before stopping and leave refused edits available with the reason.
- 03 · R-BHMV9 — Treat new relied-on supervisor behavior and fields as incompatible even if an older decoder would
  ignore them.
- 03 · R-62WE3 — Once shipped, a protocol version takes only harmless additive changes.
- 03 · R-GHG95 — An additive field must have a harmless decode default and be safe to ignore.
- 03 · R-AF6SM — Refuse incompatible supervisor protocols at handshake before transfer. Build skew alone is allowed.
- 03 · R-2ZREY — Preserve each route's refusal when a target changes beyond consent.
- 03 · R-DRQ71 — Keep checks specific to the affected operations. Avoid a generic server precondition protocol.
- 03 · R-7SXR6 — Mid-turn prompts wait for permission answers. Commands carry across turns and cancel with the turn.
- 03, 04 · R-GQR9N — Keep one UI. Losing the client cannot end a session.
- 03 · R-X0VQ2 — Preserve useful reconnection, lifecycle and resume diagnostics without logging secrets.
- 03 · R-K9R36 — Agent Restart resumes and forwards explicit stop consent unchanged. The supervisor rechecks.
- 03 · R-57JZH — Agent lifecycle verbs keep explicit targets.
- 03 · R-MQNF3 — Preserve the escaped one-line lifecycle confirmation on success.
- 03 · R-ZZXEG — Keep taught verbs, options and parsed output compatible with running and resumed agents.
- 03 · R-JEEEJ — Ordinary lifecycle actions keep the 20 s reply bound while work continues.
- 03 · R-H4XZZ — Use only accepted explicit reports, including a direct agent's protocol report.
- 03 · R-P62NG — Never replay an initial prompt on Restart.
- 03 · R-RS0C3 — Leave terminal tabs running across Restart.
- 03 · R-CWTPV — Run accepted teardown and relaunch work on server-owned tasks.
- 03 · R-JB9SF — Keep plain Restart on the session's own captured target.
- 03 · R-CMP9H — Preserve capture for ordinary resumed launches, subject to the direct protocol's correct capture.
- 03 · R-85V5V — Do not enqueue work against an unavailable host.
- 04 · R-4DZA6 — Keep relay messages whole, unchanged, at most 1 MiB outbound and 64 KiB inbound. Helm does not inspect
  content.
- 04 · R-9Z1BY — Preserve helm-owned stream flow control.
- 04 · R-G31KT — Retain events across pauses or recover through reattachment and snapshot when backlog is exceeded.
- 04 · R-R6TZG — Expose all consent, warning and status text to assistive technology.
- 04 · R-07RYQ — Escape all host-controlled display text and accessible names outside raw PTY output.
- 04 · R-BHA03 — Use the shared host-text rendering and direction isolation, including accessible names and links.
- 04 · R-7KPFS — Keep decoded host values typed as HostText.
- 04 · R-N9C6S — Compose host values with app wording through HostSentence.
- 04 · R-TVR0D — Escape every agent-controlled value, including warnings, commands, details and accessible text.
- 04 · R-1RGP7 — Do not drop agent output to relieve backpressure. Preserve attachment pause and recovery semantics.
- 04 · R-3K9DF — Use plain stretches for actions, raw values for identity and escaped text for display.
- 04 · R-67S0N — Display host text escaped including accessibility, command names, warnings and tool details.
- 04 · R-3CZP5 — Keep Guarded through the last setup step, fail closed on loss before first work, and preserve the run’s
  YOLO latch on clear.
- 04 · R-A6JEC — Apply the required settings before work, keep the named conversation exact and preserve
  capability-based restart offers.
- 04 · R-HCKBW — Serialize viewer input with ownership. A deliberate cancel acts on the open turn when handled and goes
  out once.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 01 · R-BWGME in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

Current wording at planning

> The transcript resets only once the agent names a new conversation.

Planned wording for this case

> The transcript resets only once the agent names a new conversation. Before publishing that switch, ensure reconnect
> can recover it even if the journal loses the answer. Prompts and Restart must not revert to the prior conversation
> after a published switch.

#### PR 02 · R-BPTZ2 in `CONTRACT/sessions-restart.md`

Current wording at planning

> After a session or its conversation is replaced, Restart may resume the previous conversation within a brief window,
> and Farhelm may then keep following it (accepted).

Wording approved by the maintainer for this case

> For a directly integrated agent, Restart can keep the matching conversation and transcript it selected if a clear
> completes after that decision. It still refuses a mismatch already visible at the decision.

#### PR 02 · R-BQ832 in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

Current wording at planning

> an unnamed Restart whose run is in another conversation

Planned wording for this case

> an unnamed Restart whose target differs from the runtime's conversation when Restart chooses its transcript, allowing
> a clear that finishes later to leave Restart using the earlier matching pair (R-BPTZ2)

#### PR 03 · R-BQ832 in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

Current wording at planning

> Restart is refused while the run cannot be carried safely

Planned wording for this case

> Restart, including Restart with, refuses before detaching viewers while a conversation clear holds prompts for
> delivery. Retry once they have gone through. Restart also refuses while the run cannot be carried safely

#### PR 03 · R-BWGME in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

Current wording at planning

> Prompts sent while a fresh conversation opens wait for the one the clear leaves.

Planned wording for this case

> Prompts sent while a fresh conversation opens wait for the one the clear leaves. While setup holds any such prompt,
> Restart and Restart with refuse before detaching viewers so the user can retry after delivery.

#### PR 04 · R-BWGME in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (clause 1)

Current wording at planning

> A viewer's `/clear` on a ready run discards prompts still queued at the agent, even if a new conversation is refused
> or fails. Only an idle, ready run opens a fresh conversation, never resending the initial prompt. The transcript
> resets only once the agent names a new conversation. Viewers refresh then and on a nonempty discard, which is reported
> with counts. Prompts sent while a fresh conversation opens wait for the one the clear leaves. Permission requests
> meanwhile or from another conversation are cancelled (detail).

Planned wording for this case

> A viewer's `/clear` on a ready run discards prompts still queued at the agent, even if a new conversation is refused
> or fails. Only an idle, ready run opens a fresh conversation, never resending the initial prompt. The transcript
> resets only once the agent names a new conversation. Viewers refresh then and on a nonempty discard, which is reported
> with counts. Prompts sent while a fresh conversation opens wait for the one the clear leaves. Permission requests
> meanwhile or from another conversation are cancelled (detail). The fresh snapshot also reports each input lost during
> recovery (R-650Q4).

#### PR 04 · R-BWGME in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (clause 2)

Current wording at planning

> Once the agent names the new conversation, the transcript starts with no old conversation events or omission marker,
> retaining only discard counts from this opening in this runtime (including a further discard during opening).

Planned wording for this case

> Once the agent names the new conversation, the transcript starts with no old conversation events or omission marker.
> Keep discard counts from this opening in this runtime, including a further discard during opening, and report each
> input missing on recovery (R-650Q4) as a separate warning in the fresh snapshot.

### Concern checks

- 01, 02, 04 · R-3BX7G — No. The plan adds no supervisor wire requirement.
- 01, 04 · R-6D400 — Yes. Host evidence, replay or adoption can involve earlier state. Read the terminal host SPEC and
  contract, agent host, supervisor hosts, terminal emulator, running-sessions and durability-and-upgrades. Keep old data
  readable and respect existing ownership.
- 01 · R-ZM4W8 — Yes. Recovery or stored state matters. Compare old and new readers, writes and defaults against both
  store contracts, settings-and-preferences and durability-and-upgrades. Keep independent old data intact.
- 01, 04 · R-QMPWJ — Yes. Check older live sessions against running-sessions, the terminal and agent host contracts,
  supervisor direct_agent and durability-and-upgrades. Missing evidence cannot authorize an action.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- All · No change to taught CLI commands or terminal input and output. The affected integration uses the direct agent
  protocol.
- All · No new outbound service, credential flow, trust decision or destructive action. This covers existing actions and
  their preconditions under the consent and interaction rules.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 02 · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- 02, 03 · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- 02 · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- 03 · R-3BX7G — Depends on the implementation. Resolve before choosing a representation. The supervisor must carry or
  enforce the relevant evidence. Check the protocol, grid, direct_agent and launch contracts, agent-relay,
  agent-credentials and durability-and-upgrades. Update affected fixtures and version incompatible changes.
- 03 · R-6D400 — Depends on the implementation. Resolve before choosing a representation. Host evidence, replay or
  adoption can involve earlier state. Read the terminal host SPEC and contract, agent host, supervisor hosts, terminal
  emulator, running-sessions and durability-and-upgrades. Keep old data readable and respect existing ownership.
- 03 · R-QMPWJ — Depends on the implementation. Resolve before choosing a representation. Check older live sessions
  against running-sessions, the terminal and agent host contracts, supervisor direct_agent and durability-and-upgrades.
  Missing evidence cannot authorize an action.
- 04 · R-ZM4W8 — Depends on the implementation. Resolve before choosing a representation. Recovery or stored state
  matters. Compare old and new readers, writes and defaults against both store contracts, settings-and-preferences and
  durability-and-upgrades. Keep independent old data intact.

## Release note

No release note needed.
