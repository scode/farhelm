# Show context usage in Codex (Farhelm)

The maintainer reports no context indicator in native Codex. Keep the existing percentage used and exact hover counts.
No locally estimated token counts, input/output counters or compaction threshold. The maintainer wants the actual usage,
including instructions. Use the entire window Codex reports. A report of 42,000 out of 100,000 shows `Context 42%`.
Never subtract the Codex terminal's fixed 12,000-token allowance. This measures the latest call and can lag the live
conversation. Save valid readings through supervisor updates. Keep this independent of work-summary indentation and
prompt styling.

## One supervisor PR with desktop coverage

1. Check the [app-server event](https://developers.openai.com/codex/app-server/#turn-events), the generated schema,
   [Codex token accounting](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/protocol/src/protocol.rs#L2655-L2697)
   and [synthetic fills](https://github.com/openai/symphony/blob/main/elixir/docs/token_accounting.md#context-window) at
   execution. Block on drift invalidating the assumption. The stable interface alone does not promise that the latest
   total measures occupancy. Apply the approved display exception and all spec changes below in this PR. Record the
   approval, rationale and limits in `spec-lore/HISTORY.md` per R-SMCM7. No other use for this estimate, including
   permissions, billing, selection, dispatch or automated decisions.
2. The Codex notification handler currently consumes thread/tokenUsage/updated without using it. Use the documented v2
   app-server event (check codex app-server generate-json-schema, ThreadTokenUsageUpdatedNotification). Require an
   explicit matching root threadId and active turnId, a ready confirmed root outside recovery and a known effective
   model with no unresolved model switch. Do not accept child, stale, missing, pre-confirmation or ambiguous reports or
   buffer them. Keep malformed envelope and loss handling intact. Read tokenUsage.last.totalTokens and
   tokenUsage.modelContextWindow from that same report as nonnegative signed 64-bit integers, validate through
   ContextUsage::new. Capacity must be positive, used at most capacity. Ignore invalid pairs, retaining the last valid
   reading where still applicable. Never use cumulative total, component sums or catalog sizes as the reading. Require
   positive last.inputTokens and nonnegative last.outputTokens as signed 64-bit counts whose checked sum equals
   last.totalTokens (cached input and reasoning already included). Missing, inconsistent or zero-input breakdowns cannot
   verify a normal call. Clear on those ambiguous reports with an otherwise valid pair, including synthetic window fills
   where last.totalTokens can be just a delta. Accept decreases after compaction and capacity changes. Keep ordinary
   live-line dating under R-R1Z4Y. Publishing metadata adds no activity of its own. No new request, transcript entry,
   diagnostic or compatibility warning.
3. Keep one optional pair on Codex Settings. Include it in meta() for snapshots and live replacements. Compare before
   publishing. For usage alone send SessionMetaUpdated only if the full metadata passes transcript::context_fits,
   including on clears. Preserve settings publication and existing omission rules. Reattach gets the current reading if
   it fits. Reuse the wire pair and fitting logic. The two drivers construct metadata differently, so keep Codex's model
   lifecycle in its adapter.
4. Invalidate before publishing on effective model change or lost evidence, including reroute and return, attempted
   switches with uncertain outcome, replacement turn IDs with uncertain attribution, a new run or root, successful clear
   and lost output. Trace Settings::current_model and all writers including late start responses in codex/input.rs,
   settings confirmation/readback and recovery. Do not infer model from usage. Preserve through normal turn completion,
   idle, waits, subsequent same-model turns, unsent picks, same-model refreshes and refused clears. Recheck after
   recovery. Never resurrect a retired reading. Keep the existing GUI attachment, permission, model choice, clipping and
   accessibility logic.
5. Settings is strict. Add checkpoint format 13 (next free number at execution) for all writers, retaining every prior
   reader. Preserve format 12 validation. Check raw field presence under older headers before typed decoding, including
   null. Use a frozen pair, omit when absent. Ignore unusable optional readings at restore without relaxing validation
   of any other field. Restore only for the same confirmed root and unambiguous effective model outside recovery. Replay
   the retained journal in order before exposing the result. Extend omit_driver_context with a Codex removal helper so
   the existing encoder retries without the pair before trimming history. No new store, host protocol, database or
   viewer wire change.
6. Use deterministic Codex driver fixtures. Distinguish latest 42,000 of 100,000 from cumulative 300,000. Check exact
   metadata live and in snapshots, duplicate silence, missing/null, fractional, negative, out-of-range, over-capacity
   and zero-window inputs, an ordinary full call, synthetic 2,000/100,000 and 0/100,000 fills with zero input and
   output, missing and inconsistent breakdowns, checked addition overflow, cache and reasoning subsets, compaction
   decreases, root filtering and every reset and retention case above. Check a full metadata budget and checkpoint round
   trip with journal tail and without, no change to prompt processing or transcript. Feed Codex metadata to desktop
   strip tests including reconnect, idle, 42% with three segments, 75% and 90%, exact counts, narrow layouts and queued
   count. Run focused supervisor and GUI tests and remove the assigned TODO. Add permanent v13 fixtures and expected
   views under the existing checkpoint fixture tree, declare the directory in the supervisor direct-agent CONTRACT and
   extend enforcement references. Verify bytes and actual host adoption for ACP and Codex, including a saved reading
   with no fresh report. Test old goldens unchanged, no reading on old restore until evidence arrives, future-format
   refusal, old headers with new fields, absent and invalid pairs, replay resets and replacement, full checkpoint
   omission before history loss, same-run adoption versus Restart.

Leave the effort brief, Status, direction, decisions, review section and new TODOs to plan review. In the report
reassess availability after ordinary turns, gaps and updates and recommend stopping or a next step.

## Running unattended

First verify the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a remote
for github.com/scode/farhelm over HTTPS or SSH, optional .git suffix. If not, stop before writing anything, including a
log. Never try an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, “Executing one plan”, including its claim and resume checks. After claim, resolve
the absolute path of log.md in the directory from `cargo xtask records path plan/codex-context-meter` per
`plans/.agents/outside-files.md`. Invoke agent-resumeable there immediately after checkout verification. If it exists,
read it all and reconcile the latest Decisions, actual checkout and GitHub PRs before resuming. Otherwise start fresh.
Keep notes in the record. Log significant choices and alternatives as DECISION as they happen.

Use no-workhorse mode. Never load, follow or invoke scode-galaxy-brain or scode-model-routing. Consider parallel
delegation at your own model and effort for speed, never cheaper or lower effort. Use separate workspaces for
conflicting work. You own integration and the stack. Exempt the resume check, block and report cold reads, spec and
wording reviews required by `plans/AGENTS.md`, “Sub-agents this file requires”, and the independent reviews below. Use
native agents where available and scode-harness-shellout otherwise.

### Resource watchdog

Immediately after resume setup and before delegation run the installed scode-build-goal skill's scripts/watchdog
(resolve with realpath). Follow “Resource watchdog” there for verification, thresholds, delivery and recovery. Use
farhelm-plan-codex-context-meter-watchdog.json in the executing checkout's parent, outside the record. Watch the
checkout, home, system temp, status directory and session scratch with --path every 60 seconds. Add new filesystems for
builds or workspaces by restarting. Keep default thresholds. Log handles, paths and delivery in every handoff. Reconcile
and stop previous owned monitors before starting your own. Ignore unrelated callbacks.

Prove alert, killed sampler and stale heartbeat delivery with separate five-second throwaway runs per skill. Arm observe
before sample, then check. Claude Code uses paired maximum-duration Monitors rearmed together. Interactive Codex uses
skillette-codex-wake-on-exit for both, observe with --exit-on-event. Acknowledge and rearm events, replace a stalled
sampler after checking its output. If verification fails or callbacks are unavailable, log why and run sample in the
background. Check before each workload launch and at natural boundaries, never poll. Pause launches on shortage or
monitoring failure until check passes. Reclaim only owned finished resources, stop responsible owned work if necessary,
restore monitoring without duplicate writers. Log and block on persistent failure, missing Deno or unresolved shortage.
Stop owned monitors on close.

### Stack and review

Use jjstack for a linear stack of small draft PRs with bookmarks `plan/codex-context-meter/<nn>-<short-name>`. Start
from main@origin or resume only this plan's own open stack per step 6. Stay on that base. Apply step 9 before every
push. Restructure corrections into their owning PRs including resumed work. Never mark ready, merge or edit plans/.
Follow root AGENTS.md for commit conventions, changelog fragments, tests, documentation and validation.

Before finishing each PR require one independent fresh-context **Opus High** reviewer. Supply the checkout root, range
or bookmark, goal, applicable instructions including the full test checklist when relevant, and a private findings path.
Review correctness, bugs, edge cases, invariants and acceptance criteria, design fit, simpler options and idiomatic
code. Report most severe first with file, quoted code, problem and smallest fix. Edit nothing else and touch no VCS
state. Resolve findings before moving on.

Before a substantial departure or another round of repeated repairs, reassess necessity with a fresh reviewer at your
own model and effort. Reuse a suitable checkpoint. Supply request, decisions, outline, current diff, proposed departure,
reason and simpler alternative ruled out. Bound delegates to the approved scope. Have them report unimplemented
dependencies, checks and gaps at handoff. Give the reviewer this charter.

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

Never ask in conversation, even optionally. Decide and log routine forks including in-scope reuse choices. Remove
needless machinery while preserving guarantees. For unauthorized expansion, weakened or omitted behavior or any missing
required approval, continue independent work then block per step 10 with the concrete tradeoff. A log or review cannot
authorize it. Put observations and possible follow-ups in the report. Done when the open draft stack meets the goal and
latest Decisions and each PR passed review. Delivery is a separate closing step.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- R-K9N6P restrict the approved calculation to display.
- R-GB1W8 accept only attributable reports as specified below.
- R-KMFRF preserve the adoption sequence and journal offset.
- R-QNCX4 keep checkpoint ordering and cadence.
- R-5519D continue running sessions through updates.
- R-6TQQR check changes against the shared running-session contract.
- R-3VV6W — Keep rounding, colors, frozen hover, request clearance, exact accessible counts, readiness, reset and fit
  rules.
- R-0STE1 — Usage changes no readiness or activity.
- R-W3HK1 — Use existing message kinds.
- R-4DZA6 — Keep whole ordered relay and frame limits.
- R-02TNB — Checkpoints remain opaque to the host.
- R-00SKY — Rebuild from the checkpoint and ordered retained tail.
- R-7Q1B1 — No strip Tab stop.
- R-R6TZG — Preserve accessible status.
- R-T2TN6 — Automate desktop checks.
- R-T7BJX — Flush outside updates and present before querying.
- R-VE9DD — Measure with real text.
- R-N05K3 — Use the seeded scheduler.
- R-HSMRA — Use fake channels and executor timers.
- R-RQX27 — Exercise production rendering.
- R-SMCM7 record confirmation in history.
- R-F64VS obtain approval before changing documented-interface policy.
- R-4DGJ9 reconcile affected rules.
- R-48XTJ keep dispatch exhaustive.
- R-CR9TC keep Codex behavior in its driver.
- R-H7VBZ keep current, pending and unverified choices distinct.
- R-FWH6F respect the committed root boundary.
- R-HADPJ keep malformed checkpoint refusal.
- R-FTVTY preserve frozen driver fields.
- R-05KGH use new snapshot on re-adoption.
- R-4WQD3 preserve last-active semantics.
- R-Y8JWQ choose wire by semantics.
- R-JS9B1 preserve same-version interoperability.
- R-4EKRW preserve reattachment.
- R-W79B6 disclose potential loss of display state.
- R-A2BX8 accept earlier checkpoints and running sessions.
- R-J5SR4 respect supported harness versions.
- R-AE47K keep every checkpoint readable.
- R-PS4ZX omit optional context first and keep it out of history.
- R-A6JEC preserve settings evidence and confirmation.
- R-BWGME preserve old conversation through refusal.
- R-2G0T3 retain loss handling.
- R-ZE9PQ require full metadata fit with largest pair.
- R-R1Z4Y retain live and replay dating.
- R-MG4R6 — Valid paired counts, optional replacement, omission clears.
- R-6A50T — Supply only current-run snapshot state within spare space.
- R-7KWMV — Keep output within 1 MiB.
- R-77XBE retain decoder checks.
- R-GHG95 — Keep optional tolerantly decoded metadata.
- R-BHMV9 — Preserve relied-on protocol behavior.
- R-62WE3 — No incompatible edit to a shipped version.
- R-F20D9 — Fit context last, drop gauge before number, preserve queue and settings.
- R-Q52B9 keep strip sizing.
- R-QHC43 — Pending picks and refused clears leave the active model and conversation alone.
- R-RRTQ6 — A turn survives supervisor restart.
- R-VVYHG — Keep gap notices and bounded history.
- R-0HQSX retain closed-session presentation.

### Must change

The maintainer approved the following display changes on the planning page.

- INTERNALS.md R-K9N6P. Current summary “Direct agent integrations use only interfaces documented and intended for that
  use. Leave unsupported capabilities unavailable.” In INTERNALS.md R-K9N6P append to summary and detail “For display
  only, Codex may use the latest call's reported total as a proxy for context used in the same usage report's model
  window (R-GB1W8). The field meanings for this calculation may rely on OpenAI's public implementation. No other
  exception follows.” and qualify “If the contract is missing or unclear, leave that capability unavailable.” with
  “Except for the Codex display calculation above, if the contract is missing or unclear, leave that capability
  unavailable.” Put the exception before that sentence.
- In R-3VV6W replace “Antigravity (Farhelm) shows” with “Antigravity (Farhelm) and Codex (Farhelm) show”. Add to summary
  and detail “Codex shows the latest call's token count as a proxy for context used. Keep a valid reading through
  supervisor updates when it fits, subject to the usual reset and size limits.” In supervisor R-GB1W8 summary add “Codex
  accepts only a consistent latest-call breakdown for the confirmed root's active turn and known effective model, as a
  display proxy (R-K9N6P, exclusions, resets and recovery in detail).” Replace “Quietly consume status, name and
  token-usage reports.” with “Quietly consume status, name and token-usage reports. Accept context only from the ready,
  confirmed root's active turn outside gap recovery with an unambiguous effective model. Use the latest call's total and
  the window in the same report, both nonnegative signed 64-bit integers with a positive window at least as large as the
  count. Ignore invalid pairs. For a valid pair require positive input and nonnegative output counts for that call whose
  sum equals its total. Otherwise clear the reading, since a synthetic window fill can report only the increment.
  Suppress unchanged readings. Retain the reading across turns until R-3VV6W requires a reset or model attribution
  becomes uncertain. Keep a valid reading through supervisor updates when it fits, subject to the usual reset and size
  limits.” Keep ACP behavior unchanged.

The checkpoint change follows directly from the decision to save the reading.

- Supervisor direct-agent CONTRACT R-AE47K. Replace “This build writes format 12.” with “This build writes format 13.”
  and “formats 11 and 12 can name `codex`” with “formats 11 through 13 can name `codex`”. Extend the existing ranges
  ending in –12 through –13 for unchanged fields. No current Codex context clause. Add to summary and detail “Format 13
  adds optional Codex context for the current run, conversation and model. Refuse the field under earlier headers even
  if null. Discard an unusable reading without losing the session.” Adjust numbers together if main has taken 13.

### Concerns

- R-3BX7G yes. Existing optional direct-agent metadata now also comes from Codex. Checked direct stream, helm relay and
  GUI contracts. No new dependency on peer behavior or protocol bump.
- R-6D400 and R-ZM4W8 yes. Direct-agent checkpoint and running-session adoption change. The host keeps opaque bytes. Add
  frozen fixtures and exercise old and new adoption against the agent host contract.
- R-QMPWJ check durability-and-upgrades and shared running sessions. No path or supported prior session removed. Absent
  reading stays absent until a valid report.
- R-RDJKN and R-C5698 no feedback, fetching, installer, updater, bundle or release site change. No CLI, terminal,
  outbound connection, credential, trust, consent or destructive change. No new harness or provider branch outside
  existing dispatch.

Run the whole-stack review per `plans/.agents/executing.md`, “Executing one plan”, step 11 and
`.agents/spec-compliance-review.md`, “Repeating a review”. Block on an unlisted rule change needing approval. Verified
local wording and spec corrections do not restart ordinary code review, scope review or unaffected tests.

## Release note

No release note needed.
