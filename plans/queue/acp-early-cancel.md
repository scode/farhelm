# Cancel an ACP turn as soon as the prompt goes out

## Original request

**Close the brief Escape / Ctrl+C dead window in ACP sessions.** Between the supervisor relaying a prompt and the
turn-start event reaching the desktop app, `DirectAgentView::cancel_turn` sees `self.transcript.turn().is_none()` and
drops Escape or Ctrl+C in an empty editor (a second press works once the turn starts). This window predates
`antigravity-acp-mid-turn-prompts` (#5283, #5284), which opens it more often because prompts go out immediately
mid-turn. Fix it so cancelling while a prompt is in flight before its turn-start event arrives cancels that prompt's
turn rather than doing nothing.

## Goal and scope

Make one eligible press of Escape or Ctrl+C interrupt the turn even before the desktop hears it start. Cover a prompt
sent from the editor while idle and an immediate mid-turn prompt, including the moment when the previous turn has
finished on screen and the new one has yet to appear.

**Decision.** Keep the existing meaning of interrupt. It acts on the turn running when the supervisor handles the input.
For a prompt just relayed, that is its turn unless it has finished or been superseded. In that race the interrupt can
stop the newer turn, just as it can after the desktop sees a turn start. If nothing runs, the supervisor ignores the
interrupt. The helm still counts a forwarded interrupt as attention, so it can clear a blocked mark or withdraw a
pending alert. A prompt held at the agent stays there. A guarantee tied to a particular prompt across writers would
require identifying it across the stream and is outside this fix.

## Implementation outline

Use the shared `DirectAgentView::cancel_turn` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`. Both keys already
reach it once the editor has dealt with selection, draft, menu and local queue precedence. The current guard loses a
press because the transcript learns of a turn only from `TurnStarted`. In addition to a known turn, use the evidence the
view already has on a live, usable attachment.

- Before the supervisor echoes the prompt, the view has `sending` for the prompt it handed to this attachment.
- Once the echo clears that slot, `turn_pending` covers the interval from a ready agent's `UserPrompt` to its turn
  start. The echo can be in a separate delivery, including for a prompt the editor didn't send.

Send the existing `CancelTurn` immediately through the same stamped handle as the prompt. Confirm that ordering from
`crates/farhelm-helm-client/src/terminal.rs` through the direct stream to
`crates/farhelm-supervisor/src/direct_agent/acp.rs`. The supervisor opens a turn when it relays the prompt and already
suppresses a second cancel for that turn. Waiting to replay the key on a later turn risks interrupting unrelated work.
Leave the prompt's fate alone. A warning can leave an unconfirmed prompt showing as sending until reattachment, so an
interrupt can reach an idle supervisor. Never infer acceptance or refusal from that warning.

**Startup.** Include initial prompts from the launcher, `farhelm agent create` and ordinary `farhelm spawn`. Keep
`farhelm agent prompt` disabled (R-JWP00). Cover the initial launch prompt and prompts relayed as the agent becomes
ready. A prompt that appears while starting can also be history from loading a conversation. Only an immediately
following turn start distinguishes a live prompt. Expose the existing one-event indication in `Transcript::settling` in
the adjacent `transcript.rs` through a read-only query. It already forgets history on a snapshot.

If an eligible press lands in that interval and no immediate case applies, remember one interrupt in the view for that
live attachment. Consume it on the very next output event, regardless of batch boundaries. A `TurnStarted` on the same
still usable attachment sends the ordinary interrupt, before a batch-end flush could send another prompt. Discard on any
other output, even an identical prompt, and on a new submission, losing eligibility, becoming inert, detaching,
resetting or retiring. Never arm it in anticipation of a prompt, from snapshot replay, or for an arbitrary future turn.
A known running turn remains cancellable immediately, even before the ready event. Leave status hints, queue flushing,
permission handling, transcript contents, wire format and saved state alone.

Remembering the key does not itself send input or report attention. Keep the existing passive pane interaction separate.
When the cancel goes through, the helm can also clear a blocked mark or withdraw an alert that arose since the press.

There is a pre-existing discrepancy in R-6A50T's “directly followed by its turn's `TurnStarted`, with no event between
them”. The runtime emits that pair together, but `crates/farhelm-supervisor/src/service/direct_stream.rs` can select a
viewer's refusal notice between them. A warning there discards the provisional interrupt too, so the user may need a
second press in that case. Preserve the strict next-output check. This plan leaves the sender and the protocol rule
unchanged.

## Acceptance and checks

- In `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, drive both keys through the existing GPUI harness. Stop
  delivery before the echo and again between the echo and turn start. For each case show that a single eligible press
  sends one cancel in order on the same live attachment, with no second send when the start arrives. Exercise the
  immediate mid-turn path with the old finish delivered separately, a ready agent's live echo without a local send, an
  unidentified refusal while still sending and a known launch turn before ready. Include a newer turn replacing the
  first before cancellation reaches the supervisor. Verify the newer turn gets the interrupt regardless of how the
  prompt arrived, without enabling cross-session prompting or assuming simultaneous desktop clients.
- Split a live launch prompt and a prompt released from a hold during startup from their respective turn starts. An
  interrupt in between sends nothing yet and one cancel on confirmation, even after a repeated press. With the start and
  Ready in the same batch, Ctrl+C precedes the next queued mid-turn send. A new submission, an intervening output
  (including a refusal warning), losing eligibility or a reconnect must never pass the key to a later turn. A live
  history prompt can provisionally remember the key but never emit a cancel, including when an identical live prompt
  follows it. A startup prompt inside a snapshot cannot even arm it.
- Preserve Escape's priority for the menu and newest locally queued prompt, Ctrl+C's selection and draft behavior,
  permission keys and the post-dialog Escape guard. Neither key takes back a prompt held by the supervisor. A held
  prompt alone, startup replay and ordinary idle produce no cancel.
- Inert, closed, detached and catching-up surfaces send nothing. No cancel survives a dropped attachment, retirement,
  failure or replacement snapshot. Check that the next unrelated turn sees no replay. Reuse existing coverage where it
  already establishes these constraints.
- Pair the focused desktop cases with the existing supervisor ACP cancellation and mid-turn tests, including the case
  where cancellation ends carried commands. Follow `AGENTS.md`, “Tests and validation”, for authoring and recording the
  checks. Use deterministic event boundaries. No real agent runs.

## PR shape

One fix PR. Change the cancel guard, update R-DBDAA, the module manifest and test references below, and include the
regression tests together. Replace “Nothing goes out without one” on `cancel_turn` and explain the split delivery and
startup ambiguity locally, citing R-DBDAA, R-6A50T and R-A70GF. Follow `AGENTS.md`, “Changelog fragments”, and remove
only the original TODO entry above. This plan has no prerequisite.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/acp-early-cancel` (`plans/.agents/outside-files.md`, "Files outside the repository").
Continue the same record if already opened during claim setup. If it exists, read it all and reconcile earlier work with
the checkout, open PRs and latest decisions before resuming. Otherwise start fresh. Follow that file's "When records are
pushed". Log consequential choices as **DECISION** when made, including alternatives and reasons.

Use no-workhorse mode. Stop any active galaxy-brain orchestration. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Do not delegate your own work to a weaker model or lower effort. Consider same-model, same-effort
sub-agents when they save time without costing quality. Isolate concurrent writers in separate worktrees or jj
workspaces and integrate their work yourself. Give each a bounded task inside the outline. If it needs a new mechanism,
have it leave that part unbuilt and report the dependency, incomplete work and checks. You own the stack. The resume
check, cold reads and spec reviews under `plans/AGENTS.md`, "Sub-agents this file requires", are mandatory and exempt
from delegation restrictions. Use native fresh contexts for those. For other reviewers use a native fresh context or
`scode-harness-shellout` when the demanded model is unavailable natively.

### Resource watchdog

Immediately after resume setup and before any delegation, including the resume check, start the Deno watchdog. Resolve
`scripts/watchdog` next to the installed `scode-build-goal` skill with `realpath`. Use
`farhelm-plan-acp-early-cancel-watchdog.json` in the parent of the executing checkout as the status file, outside the
record. Log its resolved path, watched paths, delivery mechanism and handles, including run IDs and directories. Carry
the running state through handoffs. On resume reconcile a fresh heartbeat first. Stop earlier monitors by their logged
handles where possible, otherwise stop the confirmed earlier sampler by its recorded pid before starting your own.
Ignore callbacks for runs you did not arm.

Run `sample --status <file>` every 60 seconds using one continuous sampler. Give it a `--path` each for the checkout
root, home, system temporary directory, status file directory and your scratch directory. Restart with any worktree or
build directory on another filesystem added. Missing paths count at the nearest existing parent. Use default alerts for
disk below 5 GiB (a quarter of capacity below 20 GiB) or below both 10% and 20 GiB, and available memory including
cgroup limits below both 10% and 4 GiB. Expect one alert, another per further quarter lost and one on recovery.

- In Claude Code arm `observe --status <file>` first and the sampler second under separate 30-minute Monitors. Treat
  each output line as a notification. Expiry is routine, early exit is failure. Whenever either needs rearming, stop the
  other and rearm both in that order, then check.
- In interactive Codex use the `skillette` skill's `skillette-codex-wake-on-exit` entry for two separate runs. Arm
  `observe --status <file> --exit-on-event` before the sampler since it relays only new events. Then check and continue.
  Callbacks arrive at turn boundaries. The sampler should never exit. Acknowledge callbacks, rearm the observer after
  its exit 10 on an event or newly stale heartbeat (two sample intervals), then check and act. For STALE first stop the
  hung sampler through its own wake-on-exit stop handle, inspect its stdout log for missed alerts and restart it after
  the observer. Use only owned handles.
- Prove delivery each session before the real monitors. Use fresh scratch status files and the same mechanism with
  `--interval 5`. Confirm `--synthetic-alert` delivers ALERT, killing a throwaway sampler by its status pid reports
  exit, and an observer armed before a sampler with `--stall-after 2` reports STALE within two intervals of the missed
  sample. Stop the throwaways. If unavailable (including one-shot Codex) or verification fails, log why and use a plain
  background sampler with boundary checks. Do not poll or lengthen the interval. Process exit alone cannot deliver
  intermediate alerts. Without Deno pause launches until available.
- Run `check --status <file>` before every workload launch including the first on resume, after arming, at delegate
  returns, PR completion and handoffs. On ALERT, WORSE or a shortage pause launches. Free only your gated worktrees and
  owned build leftovers, wait for or stop the responsible delegate. Log a blocker if still short. On STALE, ERROR,
  monitor death, stale heartbeat or unreadable source, pause launches and restore monitoring, stopping a hung sampler
  before replacing it. If a replacement dies before sampling or a source remains unreadable, log a blocker and wait
  until the next natural boundary to retry. FRESH and RECOVERED need only the check. Resume launches only on a passing
  check. Stop owned monitors at close using TaskStop, wake-on-exit stop or the owned fallback process.

### Scope and decisions

Before a substantial departure from the outline, or before another round of repairs to a repeatedly corrected component,
reassess its necessity. Use a fresh reviewer at your own model and effort, reusing a suitable independent checkpoint
where possible. Give it the request, decisions, outline, repository constraints, implementation paths, current diff,
proposed change, why it is needed, the simpler alternative ruled out and a private findings file. Use this charter in
full.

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

Decide routine forks within scope, including close reuse decisions after reassessment. Remove unnecessary machinery
while preserving the agreed behavior. A review or a log entry cannot authorize wider scope, a weaker guarantee or
omitted behavior. Use an agreed fallback or pause dependent work, finish independent work and block under
`plans/.agents/executing.md`, "Executing one plan", step 10. Never ask anything in conversation, even an optional
question or offer. Put useful caveats and possible follow-ups in the report. Later Decisions win. When they narrow
scope, remove the excluded work and its gates.

### Stack and review

Use `jjstack` to build a linear stack of small reviewable draft PRs on `main@origin` or resume this plan's own open PRs
per step 6. Use `plan/acp-early-cancel/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold corrections into
the right PR, including earlier runs' PRs, and avoid intermediate churn. Leave every PR draft and never merge. Follow
`AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation". Apply the "Instructions by path"
reading list and the documentation pass. Remove the covered entry from `TODO.md` in the last code PR. Never edit
`plans/` as part of the stack. Only queue commands move its state.

Before finishing each PR, require a single independent fresh-context reviewer on **Opus 5.5 at high effort**. Pin that
model and effort. Supply the executing checkout's root, the PR's exact commit range or bookmark, the acceptance
criteria, the rules that apply, a private findings file and this charter. For changes to tests or fixtures, also supply
the full text of `.agents/test-authoring.md` verbatim.

> Check the PR for correctness (bugs, missed cases, broken invariants and behavior against the acceptance criteria),
> design (fit with the codebase and goal, and whether a simpler design would do) and idiomatic use of each language.
> Write findings to the named file, most severe first. For each, give the file, quote the code, explain what's wrong and
> suggest the smallest fix. Change nothing else and touch no version-control state.

Address the findings before moving on. This gate is separate from the required spec reviews.

The goal is met when the open PRs together meet the acceptance criteria and latest Decisions and each has passed its
gate. Then complete the whole-stack spec review and delivery under steps 11 and 12, including the report and close. The
release note is for release curation only.

## Spec compliance

### Must honor

- R-ATSYP — keep local ordering, immediate mid-turn sends where allowed, and Escape's newest-local-first behavior.
- R-7SXR6 — preserve replacement and carried-command cancellation, including the permission hold.
- R-JE2Q9 — keep the launch prompt as the first protocol turn.
- R-CJ1T5 — cover an initial prompt from `agent create` or ordinary `spawn`, whether given as text or a file.
- R-26DT9 — preserve Antigravity (ACP) support for initial prompts.
- R-EA1D2 — never resend a launch prompt on Restart.
- R-JWP00 — keep the helm's refusal of `farhelm agent prompt` for running sessions.
- R-A6JEC — apply launch settings before that initial turn.
- R-N40W8 — keep the ask bar's shown choices, keys and 400 ms guard.
- R-QHC43 — Escape dismisses the open slash menu without cancelling or clearing.
- R-0STE1 — preserve startup, ready and failure transitions.
- R-0HQSX — keep closed transcripts viewable with no editor.
- R-RRTQ6 — disconnect alone never cancels work.
- R-89Q4W — do not repurpose or loosen the prompt send gate.
- R-51AQN — retain slash menu dismissal through the next edit.
- R-K1HWE — keep permission key handling separate.
- R-40VYY — closed and inert surfaces do not keep editor focus.
- R-F8PMQ — preserve draft and chip lifetime.
- R-1S9PD — keep attachment handling unchanged.
- R-A70GF — preserve uncertain sending, snapshot reconciliation and no resend.
- R-CZFGC — use the surface's own live attachment.
- R-48NJ4 — a reattach starts with a fresh snapshot.
- R-F20D9 — keep sending and readiness cues truthful.
- R-P8XKC — retain editor submission and answer behavior.
- R-Y35VV — leave PTY input and waiting items alone.
- R-6V6DF — take fresh presses after submission.
- R-REG31 — suppress held and rapid repeat Escape after the last layer closes.
- R-RPNXY — leave a second Escape to the next open layer.
- R-9K1CK — keep composing and held Enter protections.
- R-X7RG1 — respect Escape layer ordering.
- R-RWZ0K — leave focus on the editor during never-focus menu dismissal.
- R-X9JFN — preserve slash popover ownership.
- R-BKMZE — use one cancellation action.
- R-9ZHBH — no extra interceptor.
- R-ZTWH0 — preserve armed capture.
- R-R3P45 — leave terminal pass-through alone.
- R-KJ5VF — both interrupts share semantics after their own priorities.
- R-0GZCQ — retain visible errors.
- R-48XTJ — no new harness-specific branch.
- R-S6GA7 — leave accepted work server-owned.
- R-T2TN6 — verify without a human.
- R-N05K3 — use the GPUI seeded scheduler.
- R-HSMRA — use ordered fake input and executor time.
- R-T7BJX — park outside window updates and render before queries.
- R-WHJ9X — retained unreachable surfaces stay inert.
- R-D7EJM — displaced surfaces stay inert.
- R-2N7QS — no per-action tracking across reset.
- R-HTCR3 — keep stream recovery independent.
- R-97RYH — preserve existing outcome reporting.
- R-G9KB0 — use the focused session.
- R-5NHH8 — allow ordinary input before redraw.
- R-YT23K — preserve explicit guards.
- R-XRNS6 — do not reinterpret keyboard input as consent.
- R-GTBE3 — keep one stream per surface.
- R-APDH7 — leave transport to the helm client.
- R-NBRS5 — no UI channel command.
- R-MG4R6 — use the neutral input.
- R-W3HK1 — keep message framing intact.
- R-6A50T — distinguish ready relays, startup history and snapshots.
- R-4DZA6 — relay the existing input unchanged.
- R-650Q4 — preserve checkpointed input delivery.
- R-HCKBW — keep bounded refusal warnings.
- R-2G0T3 — keep permission lifetime and withdrawal behavior.
- R-S4ME6 — preserve replacement and post-cancel holds.
- R-ZE9PQ — respect snapshot, live and readiness ordering.
- R-8XZ82 — cancellation counts as attention.
- R-46MDH — only evidence for this session counts.
- R-0Y33Y — leave passive interaction detection intact.
- R-11XY6 — leave passive interaction throttling intact.
- R-KAMR0 — retain blocked-mark clearing for user cancellation.
- R-PXT0D — keep input whole, ordered and never resent.
- R-X79PX — count a forwarded direct-agent cancellation as user input.
- R-QFDQ8 — read only the direct input tag to decide whether it counts as attention.
- R-1CJ8X — keep the helm's existing alert attention hook.
- R-Q43TG — Count attention only from the wait or report onward.
- R-JGNN8 — Withdraw held alerts when their own cause ends.
- R-7MAKJ — Passive interaction alone cannot clear a mark.
- R-MXQDN — Use the resolved host and session pair.
- R-85V5V — Queue no operation for a disconnected host.
- R-NDD3T — Cancelling a turn creates no session lifecycle status.
- R-ZXCRA — A blocked session still reads as waiting.
- R-3N5WK — Keep raw status independent of blocked marks.
- R-ECBZT — The supervisor clears detected waiting on evidence.
- R-66338 — Preserve the independent blocked field.
- R-F0H4X — Preserve effective waiting for ordering and filtering.
- R-12H9H — Keep lifecycle guards on raw status.
- R-E7RV8 — ACP Waiting follows pending permission requests.
- R-5TEBF — Use protocol evidence for waiting alerts.
- R-5SAXR — Preserve the existing sound triggers.
- R-KTGQA — Keep the open session quiet while active.
- R-3CS6X — A finished turn sends no ntfy alert.
- R-85PA5 — Leave the sound decision to the existing owner.
- R-E37RX — Direct-agent status comes from the runtime.
- R-Q4M6Z — Keep sampling off the input path.
- R-N0Z5E — Preserve the runtime's status precedence.
- R-N004A — Keep keys with the focused control.

### Must change

In the fix PR, update R-DBDAA in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`. Retain its three current tests
and add the new ones to `enforced_by`. This is a module rule. The existing product rule R-ATSYP still applies.

**Base summary**

> Escape in an empty editor drops the last queued prompt, then cancels the turn; Ctrl+C with nothing selected clears the
> draft, then cancels the turn.

**Base detail**

> Escape in an empty editor takes back the most recent thing the user asked for first: the last queued prompt, and only
> with the queue empty does it cancel the turn. Ctrl+C keeps the terminal's meaning of interrupt without costing a draft
> by accident: with text in the editor it clears it, and with the editor empty it cancels the turn. Both send nothing
> while no turn runs or the surface cannot send. Prompts the supervisor already holds (shown queued at the agent) are
> not taken back; Escape drops only the local queue's last prompt.

**Required summary**

> In an empty editor Escape drops the newest locally queued prompt first. Ctrl+C with nothing selected clears any draft
> text first. Otherwise in the empty editor either asks once, immediately, to cancel the current turn, only on a live
> usable attachment showing an open turn, a prompt still sending on that attachment, or a prompt relayed while ready
> whose turn start is pending. Otherwise, only after a live prompt while starting, keep at most one such interrupt just
> for the next output. Send it once only for an immediately following turn start on the same continuously usable
> attachment, before any more prompts. Discard it on any other output, new submission, loss of eligibility or reset.
> Neither key retracts a held prompt or retries (detail).

**Required detail**

> The editor's keys keep their usual guards and menu priority (R-REG31, R-51AQN). Escape takes back one local prompt per
> press. Ctrl+C leaves that queue alone.
>
> A turn can be running before the viewer hears of its start. There can even be a gap between seeing the previous turn
> finish and seeing its replacement start. A live send or ready-phase relay spans that gap. A known turn needs no
> further ready signal. A closed, inert, retired or catching-up surface cannot send.
>
> A live prompt during startup may be history, the launch prompt or one the supervisor just released from a hold. Only
> the next event can establish that the prompt went to the agent (R-6A50T). With no immediate case, a press then waits
> only for that evidence. Repeated presses in the same gap still send at most one interrupt. Another prompt, a warning
> or a phase change consumes it without sending. Snapshot history never qualifies. A replacement snapshot, a failure or
> loss of the attachment drops the pending press, even if the surface later shows a turn. The ordinary rules for sending
> prompts and settling held prompts do not change (R-89Q4W).
>
> Interrupt targets whatever turn is open when the supervisor handles it. A prompt can still show as sending after a
> refusal (R-A70GF), or another turn can already have taken over. With no turn open there is nothing to cancel. The
> request still counts as user input (R-KAMR0, R-8XZ82). There is no retry on a later event or attachment.

In the same PR, add `session-status-row` to `implements` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`. The
desktop decides when a cancel goes out, so its routing must include R-KAMR0. The helm still owns how a cancel clears a
blocked mark. Check that routing the desktop view now includes that part, and that the existing allowance explanations
for file and summary size still hold.

### Concerns

- R-3BX7G — No. The same input goes over the same ordered direct stream. No change to what either peer accepts, protocol
  versions, fields, defaults, framing or snapshot fixtures.
- R-6D400 — No. Host messages, adoption, checkpoints and replay are unchanged.
- R-RDJKN — No. Nothing uses the release site or feedback endpoint.
- R-ZM4W8 — No. No stored format or restart behavior changes in the desktop, helm or supervisor.
- R-QMPWJ — No. Old sessions and resumed conversations retain their existing paths and accepted inputs.
- R-C5698 — No. No installation, update, bundle or published layout changes.
- No CLI or terminal changes. Only the desktop's direct-agent editor accepts an existing interrupt earlier.
- No new outbound connection, credential flow, trust decision or destructive operation. Cancellation already exists.
- No per-harness or per-provider branch. Use the same live view state for all.

Run the independent spec reviews required by `plans/.agents/executing.md`, “Executing one plan”, steps 8 and 11, before
pushing the spec edit and before delivering the whole stack. Fix findings and rerun incomplete reviews. Block per step
10 on any unlisted rule change needing the maintainer unless a later decision explicitly approves it.

## Release note

No release note needed.
