# Show context beside the prompt

Request: “For the native Farhelm terminals, can we display the context used and the number of tokens in and out, similar
to what Code has by default?” Use the mockup as source of truth. “Can we make the progress bar always visible and not
just at the amber and red levels?” The maintainer approved the linked mockup. For auto-compaction, “Let's only show the
information when we are confident that we have it.”

## Delivery and bounds

One feature PR. The shared strip and Antigravity are independently useful on main.
[Usage mock](https://snippets.scode.org/s/farhelm-usage/), revision 446ed5e5852bbda5d3bdc39389501d890ac31451, is the
visual and interaction authority for usage in Antigravity. Treat demo controls, elapsed times, story and sample values
as fixtures. Existing behavior outside usage stays. If unavailable use this written equivalent. Compare the actual strip
to those scenes before delivery.

- Only documented ACP v1 [usage_update](https://agentclientprotocol.com/protocol/v1/schema) gives us this pair. It
  doesn't give us input and output totals. Leave them absent. No tokenizer, derived deltas, discovery in private fields,
  file or TUI parsing, polling, model request, cost, rate limit, account quota, change to a terminal or new user action.
- The other two previews illustrate a later integration, outside this PR. Codex's separate queued integration excludes
  usage. Once available, consider thread/tokenUsage/updated for the active parent, replacing cumulative
  total.inputTokens and total.outputTokens, never summing notifications or adding cached and reasoning subsets again.
  Separately consider last.totalTokens relative to a known positive modelContextWindow as approximate context. Verify
  the denominator and scope against that version. A
  [configured Codex limit](https://developers.openai.com/codex/config-reference/) may count only growth after a prefix.
  Do not treat it as a confirmed threshold for the whole window. For Claude later, check
  [getContextUsage](https://code.claude.com/docs/en/agent-sdk/typescript) (summary mode, isAutoCompactEnabled and
  optional autoCompactThreshold, verify units before using) and session modelUsage (distinct cache components and
  subagent scope) independently. Keep absent metrics independent, mark estimates, and label scope in the hover. Don't
  ship speculative fields, SDK code or switches here.

## Implementation outline

1. Extend the tolerant direct-agent SessionMeta in farhelm-proto with one optional defaulted, omitted-when-absent
   context pair (used, size). Fixed u64 counts. Validate size > 0 and used <= size. Keep the existing message kinds. No
   protocol bump for an ignorable addition, no changes to the strict outer checkpoint or agent-host protocol. Verify the
   same-version tolerance and old checkpoint reads. No new store.
2. In farhelm-supervisor direct_agent/acp.rs split usage_update from the ignored session_info_update. Accept only a live
   ready conversation's session/update with an exact matching sessionId, outside load replay. Leave other updates'
   filtering intact. Ignore absent, fractional, negative, wrong type, invalid pair or duplicate samples silently.
   Preserve normal handling of damaged protocol and gaps. Replace atomically even on decreases, including zero. Use
   existing SessionMetaUpdated and snapshot meta, not transcript entries. Keep R-R1Z4Y line accounting while working.
   Publishing metadata adds no activity of its own, including while idle or waiting. No timer change, new work, queue
   mutation, transcript invalidation or focus effects. Keep bounded ordered delivery. Check every metadata producer,
   trim and restore path. Include usage in existing byte checks. Drop this optional pair first wherever it could
   otherwise evict data, trigger fallback or reject an otherwise valid frame, checkpoint or request. Preserve pending
   work, config and actions. Use one eligibility check on snapshots and live metadata. If the full metadata with the
   largest encoded pair cannot fit the live replacement event, omit context from both and skip usage-only publications.
   Otherwise a tick could remove commands from an attached viewer. Still send real settings changes as usual. Check old
   and new readers and validate the pair on Farhelm stream decode too.
3. Scope to the current run, conversation and active model. Keep across turn boundaries, ordinary settings refresh and
   failed/refused clears. Clear on successful conversation switch, model identity change (use accepted config IDs) or
   lost output. Never seed a fresh run (including Restart) from the old reading or load history. On viewer reattach or
   supervisor adoption use only recovered same-run meta and ordered journal updates. Metadata replacements and snapshots
   replace even with absence. Hide until a fresh snapshot on reconnect. Hide while disconnected, starting or closed.
   While connected and ready show even idle or with a request or form. Use shared hover help with the standard frozen
   reading while open. Suppress or dismiss help if it would obscure a request or form.
4. In farhelm-gui direct_agent/view/prompt_strip.rs fit existing strip first, preserving settings, key hints, queue and
   experimental marker. Insert in spare rule space immediately left of the far end with one cell separation, right
   aligned. Same dim monospace and sizing as strip values. Eight small segments (5 by 9 with 2 between at reference
   size), then one cell then `Context 42%`. Percent = floor(100 × used / size) with widened integers. Round displayed
   percent × 8 / 100 half up, 1–7 filled for 1–99%, none at 0%, all at 100%. Gauge stays present at all levels. Empty
   segments use rule color. Filled and text dim below 75%, amber from 75%, red from 90%, reverting immediately on lower
   readings. Use the reported window as denominator. No alerts or predicted compaction. Future previews only show a
   separate white tick and hover line with a confirmed enabled threshold in the same units and scope. No marker in ACP.
   Use existing theme roles with readable contrast. Measure against widest 100% at current font, including gaps. Only if
   space runs out omit gauge, then omit entire usage. No change in height, no scrolling, no cut numbers, no reflow on
   ticks. Hover the visible group for `Context · 442,500 of 1,048,576 tokens` with actual grouped integers, bounded
   inside the window. Expose the exact reading on demand through existing accessible strip semantics even at narrow
   widths, no live chatter or new tab stop.
5. Co-change specs in the same PR (summary and detail together, check history and manifest coverage). Add a
   direct-agents product rule for last reported context, visibility, coloring, fit priority, hover and accessible
   reading above. Extend the GUI strip rule R-F20D9 (currently settings, rule, queue and exp) with the measured fit
   above. Amend direct stream R-MG4R6 and R-6A50T (currently no usage) for optional last reading in snapshot and live
   replacement metadata. Change R-GB1W8 (currently consumes usage and session info unchecked) for the exact validation,
   retention and reset semantics above, still quiet. Amend R-PS4ZX and R-ZE9PQ to omit context first under size pressure
   and require the common live fit check above. Keep all existing priorities thereafter. Preserve frozen checkpoint
   rules, running sessions and skew. Remove the covered TODO and resolve
   review_feedback_queue/context-usage-never-shown.md and its index per local rules if still queued. No website pages or
   plan edits.

## Proof

Use existing fixture and focused test paths. Pin missing and present same-version JSON and old checkpoint adoption,
valid notification through attached viewer and second snapshot, malformed and unrelated sessions, duplicates, decreases
and changing denominator, model switch, gap, load replay, clear failure and success, Restart, same-run recovery, full
bounds with outstanding requests and unchanged history and status. Include a snapshot whose commands fit there but would
be cut by a live replacement. Verify usage alone preserves commands and transcript generation even for an older viewer.
Check rendered states at 0, 42, just below and at 75 and 90, 99, 100 and max integer sizes. Inspect real text fit across
320, 430, 431, tier edges and wide at normal and largest size with long settings, queue, empty settings, short panes,
forms and requests. Exercise hover, accessibility, unchanged keyboard order, editor position and transcript scroll, and
absence without a reading. Use synthetic inputs, no live harness turns.

## Execution

First verify the nearest enclosing Git worktree or jj workspace (including a .git file) has a remote for GitHub
`scode/farhelm`. Never try an outer checkout if this fails. Stop without writing anything, including a log, and report
the wrong checkout. Paths in this plan are relative to the checkout the executing session runs in.

After claiming, resolve `log.md` under `cargo xtask records path plan/direct-agent-usage` per
`plans/.agents/outside-files.md`, “Files outside the repository”. Invoke `agent-resumeable` immediately with the
resolved absolute log path. Start fresh if absent. Otherwise read the entire log, reconcile it against the checkout,
open PRs and latest decisions and resume per `plans/.agents/executing.md`, “Executing one plan”. Start the resource
watchdog below right after that protocol and before delegating.

Farhelm requires no-workhorse mode. If galaxy-brain is already active, block before dependent work. Never load, invoke
or follow `scode-galaxy-brain` or `scode-model-routing`. Never delegate implementation to a weaker model or lower
effort. Consider same-model, same-effort parallel help where it saves time without sacrificing quality. Isolate
concurrent writers in separate worktrees or jj workspaces and integrate their work yourself. Use native agents where
available and `scode-harness-shellout` for unavailable models. Keep the named PR reviewer at the selected model and
effort. The resume check, cold reads of a block or report, spec review and applicable user-facing text review are exempt
per `plans/AGENTS.md`, “Sub-agents this file requires”.

Use `jjstack` for one small draft PR on the step 6 base, `main@origin` or this plan's own open PRs on resume. Use
`plan/direct-agent-usage/01-usage`. Keep any stack linear. Restructure corrections into the owning change including on
resume. Never build on another plan, rebase mid-run, mark ready, merge or edit `plans/`. Use only the queue script for
state. Follow steps 8–12 including the claim and records checks before each push. Follow root `AGENTS.md`, “Conventional
Commits”, “Changelog fragments” and “Tests and validation”. Leave website docs and screenshot scripts alone.

## Independent review

Before finishing each PR require one fresh-context **Opus High** agent with no author conversation. Give it the
execution checkout root, exact range, private findings file, the goal and decisions, applicable instructions and full
test-authoring checklist. Have it check correctness, bugs, missed cases, invariants, acceptance criteria, fit to this
design and codebase, simpler alternatives and idiomatic Rust. Report most severe first with file, quoted code, problem
and smallest fix. Write only the findings, touching no VCS state. Resolve findings before spec review.

Before departing substantially from this outline or repairing the same component repeatedly, reassess its necessity with
a fresh agent at your own model and effort. Reuse a suitable checkpoint. Supply the request, decisions, outline, current
diff, proposed departure, why needed, simpler alternative ruled out and private findings path. Use this charter.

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

Keep delegates within the outline. Have them leave unapproved mechanisms unbuilt and report dependencies, checks and
gaps when they return. Decide routine forks including close reuse calls within scope, logging major choices as DECISION
with alternatives. Drop unnecessary machinery. Respect later scope reductions by removing excluded code and checks.
Never ask in conversation, even optionally. Continue independent work and block under step 10 for a required decision
without a settled fallback, including an expansion, weaker guarantee or omitted behavior. A review or log entry cannot
authorize one. Put information and optional follow-ups in the report. Done means all acceptance criteria and latest
Decisions are satisfied and every draft PR exists and has passed its gates. Deliver the report as the closing step.

## Resource watchdog

Resolve the installed `scode-build-goal` skill's `scripts/watchdog` with `realpath` and run it with Deno. Put
`farhelm-plan-direct-agent-usage-watchdog.json` in the executing checkout's parent per “Placing the files”, outside the
record. Sample every 60 seconds with a separate `--path` for checkout, home, system temporary directory, status
directory and own scratch. Restart to add any worktree or build directory on another filesystem. Missing paths use the
nearest existing parent. Defaults alert below 5 GiB free (a quarter on filesystems smaller than 20 GiB) or below both
10% and 20 GiB, and for memory including cgroups below both 10% and 4 GiB. Alerts repeat on each further quarter lost
and once on recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

## Spec compliance

Run the execution reviews in `plans/.agents/executing.md`, “Executing one plan”, steps 8 and 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. A change outside this list needing maintainer approval blocks
under step 10. Verified local text and spec corrections do not restart ordinary code review, scope reassessment or
unaffected runtime checks.

### Must honor

- INTERNALS.md R-K9N6P — documented fields only.
- R-48XTJ — no shared harness branch.
- R-Y8JWQ — verify compatibility on the chosen shape.
- crates/INTERNALS.md R-07KG1 — GUI uses the stream.
- R-8F135 — cross-service types stay in proto.
- CONTRACT/durability-and-upgrades.md R-0776A — mixed builds remain normal.
- R-JS9B1 — same version interoperates.
- R-5V0X2 — no other protocol's fixtures.
- R-5CS5T — local and remote follow the same rules.
- SHARED/running-sessions.md R-A2BX8 — adopt old sessions.
- CONTRACT/harness-antigravity.md R-GXK7M — ACP surface only.
- CONTRACT/session-status-row.md R-4WQD3 — usage at rest leaves age alone.
- Supervisor service/status R-R1Z4Y — retain ordinary line accounting.
- Supervisor direct_agent CONTRACT R-AE47K — preserve all checkpoint formats and goldens.
- R-HADPJ — unreadable checkpoints stay safe.
- R-2G0T3 — untouched exact requests and gap handling.
- R-A6JEC — model and conversation follow authoritative reports.
- R-BWGME — publish switches only after checkpoint.
- Supervisor direct_agent INTERNALS R-CR9TC — ACP driver owns protocol.
- R-FTVTY — tolerant metadata only.
- R-QNCX4 — unchanged cadence.
- R-05KGH — atomic attachment and rebuild.
- CONTRACT/direct-agents.md R-QHC43 — labels, settings order and fit first.
- R-Q52B9 — secondary size and short-pane cap.
- R-0STE1 — readiness independent of usage.
- R-0HQSX — keep ended transcript.
- R-N40W8 — preserve visible actions and guards.
- R-YC4WY — forms and buttons stay visible.
- CONTRACT/keyboard-focus.md R-R6TZG — accessible status.
- CONTRACT/desktop-chrome-and-ui.md R-3WZ1J — 320 px floor.
- R-7WYCK — standard hover delay.
- R-2PSBB — normal placement where room permits.
- GUI direct_agent CONTRACT R-48NJ4 — snapshot before events.
- R-XJGTX — shared terminal sizing.
- GUI direct_agent INTERNALS R-7Q1B1 — unchanged focus order.
- R-9AFFA — leave transcript and selection untouched.
- GUI components CONTRACT R-ZXHK1 — theme tokens.
- GUI layers CONTRACT R-3G09N — layer manager draws tooltip.
- R-F4JWS — single tooltip.
- R-KYSGE — normal hover snapshot, no replacement of showing tooltip on redraw.
- R-FF25S — pointer rest delay.
- R-AVV1M — short help fits card.
- crates/gui/INTERNALS.md R-T2TN6 — automated GUI coverage.
- crates/gui/farhelm-gui/INTERNALS.md R-VE9DD — real text for fit.
- CONTRACT/global.md R-BN9KY — “Validate size > 0 and used <= size”, “widened integers”. Only numbers reach the readout.
- crates/farhelm-proto/CONTRACT.md R-5MTN3 — “SessionMeta in farhelm-proto” keeps one wire definition.
- R-AF6SM — “Verify the same-version tolerance” leaves the hello unchanged.
- R-GHG95 — “optional defaulted, omitted-when-absent” on tolerant SessionMeta.
- R-BHMV9 — No additional activity or queue mutation and “Drop this optional pair first” keep the field dispensable.
- R-62WE3 — “No protocol bump for an ignorable addition” fits the shipped-version rule.
- R-1RGP7 — “Keep bounded ordered delivery”. Fit before publishing. Never drop published events for backpressure.
- crates/farhelm-proto/src/direct_agent/CONTRACT.md R-W3HK1 — “Use existing SessionMetaUpdated and snapshot meta” keeps
  framing and tags.
- R-77XBE — “Fixed u64 counts. Validate size > 0 and used <= size”. Keep validation on stream decode as well as at ACP
  ingress.
- R-7KWMV — “Include usage in existing byte checks” preserves 1 MiB output and all input bounds.
- crates/farhelm-proto/src/direct_agent/INTERNALS.md R-BXCXR — “Pin missing and present same-version JSON” extends
  existing variants.
- crates/farhelm-helm/src/sessions/CONTRACT.md R-4DZA6 — “Use existing SessionMetaUpdated” leaves the relay opaque.
- R-9Z1BY — “Keep bounded ordered delivery” uses existing pause and resume.
- R-G31KT — “Hide until a fresh snapshot on reconnect” works after backlog detach.
- crates/farhelm-helm-client/CONTRACT.md R-GTBE3 — “Hide while disconnected” follows this attachment.
- R-6TMK4 — “Preserve normal handling of damaged protocol” distinguishes ignored ACP samples from malformed Farhelm
  stream messages.
- crates/agent-host/CONTRACT.md R-02TNB — “no changes to the strict outer checkpoint or agent-host protocol” keeps
  checkpoint contents opaque to the host.
- R-7ZG3F — “Include usage in existing byte checks” preserves acceptance limits.
- R-00SKY — “only recovered same-run meta and ordered journal updates” keeps adoption order.
- R-6Z86Z — “no changes to ... agent-host protocol” preserves lifecycle frames.

- R-KT45S — Limit the effect to the originating session.
- R-5519D — Keep sessions alive across supervisor restart.
- R-SNEXS — Preserve permanent host surfaces.
- R-X7A0R — Preserve experimental marking.
- R-P2FZ3 — Keep the local terminal styling and draft position.
- R-07RYQ — Escape all host text.
- R-TVR0D — Include accessible names.
- R-67S0N — Keep host sentences for reported names.
- R-MVNCQ — Use existing experimental flag.
- R-K1HWE — Leave guards and highlights unchanged.
- R-Q76YA — Preserve reader position.
- R-AMCX3 — Avoid counter announcements.
- R-1CA9Z — Use shared owners.
- R-GXHZE — Use shared placement.

- R-B9WN9 preserve raw terminal mode.
- R-569FE guard against output mistakes.
- R-G7KCV preserve bounded journal and gaps.
- R-D5JYH leave the host contract and goldens intact.

### Must change

All are routine consequences of the approved design in the feature PR. Quoted excerpts identify the affected text. Keep
the rest. The first three rules are in the supervisor's direct_agent CONTRACT, the fourth in the GUI direct_agent
CONTRACT and the last two in the protocol direct_agent CONTRACT.

- R-GB1W8. Append to summary “Consume session info and usage quietly. Keep only valid context for the current ready run,
  conversation and model, with the resets below.” Replace first two sentences of detail (“usage_update and
  session_info_update ... without checking their fields”) with “Ignore session_info_update without checking its fields.
  Take usage_update only from a ready conversation's session/update with its exact sessionId, outside load replay.
  Replace the last reading only for a changed pair of unsigned 64-bit token counts with 0 ≤ used ≤ size and size
  positive, including decreases. Both updates stay quiet. Keep the reading across turns, ordinary settings refreshes and
  unsuccessful clears. Forget it on a new run, a conversation switch, a change of active model or lost output. Recovery
  uses only that run's recovered metadata and ordered journal tail.” Keep the existing notice sentence.
- R-PS4ZX. Add to summary after “meta and plan updates are cut live and not kept” the words “, and optional context
  gives way first at size limits”. Replace “the oldest transcript, which is only display history, is still shed first”
  with “omit optional context first, then shed the oldest transcript” and “The session's meta and plan are kept whole”
  with “Apart from that optional reading, the session's meta and plan are kept whole”.
- R-ZE9PQ. Append to summary “In snapshots and live metadata, drop context before it costs any other data.” Insert
  before “When the state would take more than half” the sentence “Omit the optional context reading first whenever
  including it would displace other data or trigger a fallback, in snapshots and live updates alike. Also omit it from
  both if untrimmed metadata with the largest pair would exceed the live event limit.”
- R-F20D9. Append after the strip sentence in summary “Fit context only in spare rule space, dropping its gauge first,
  then the whole reading.” Add after “A tick never changes the strip's height.” in detail “Fit the strip without context
  first. In the rule left over, align the reading to the right before the far end, a cell clear. Measure Context 100% at
  the strip value size with gaps and the eight segments. Drop the segments first and the whole reading next. Never cut a
  number, reflow the strip or change its height for context. Keep exact counts accessible even when the reading doesn't
  fit.”
- CONTRACT/direct-agents.md, no current rule. Summary “While connected and ready, Antigravity (Farhelm) shows the last
  available context reading (subject to metadata size limits) for this run, conversation and model on the prompt strip,
  even when idle or awaiting an answer. Use spare space only, dropping the gauge before the percentage. Give exact
  counts on hover when clear of requests and forms, and to assistive technology even where only the latter fits. Use dim
  fill and text, amber from 75% and red from 90%. Infer no totals or compaction threshold. Follow the resets below.”
  Detail “Show Context and the whole percentage used, rounded down. Draw eight segments at every level that fits. Round
  the displayed percentage to the nearest eighth, ties up, filling none at 0%, all at 100% and one to seven otherwise.
  Use dim text and fill below 75%, amber from 75% and red from 90%, including on decreases. On hover show Context · used
  of size tokens with grouped counts, unless it would obscure a request or form. Add no tab stop or announcements. Hide
  until the current attachment supplies the reading. A fresh run, conversation, model or lost output needs a fresh
  reading. Omit unavailable counts.”
- R-MG4R6 currently lists “the session's advertised modes, configuration options (model, effort and others) and
  commands” with no usage. Append to the summary and first detail paragraph “Each live metadata update replaces the
  optional context reading. It holds the agent's reported tokens used and capacity as unsigned 64-bit counts, with a
  positive capacity and usage at most that capacity. Absence clears the reading. The pair may be omitted for space
  before displacing any other data.” Evidence “Metadata replacements and snapshots replace even with absence.”
- R-6A50T currently says “the advertised modes and choices, the plan” without a reading. Append to summary and first
  detail paragraph “The snapshot's metadata supplies the current run's context reading (R-MG4R6) when available and
  space permits without displacing other data. Absence clears any prior reading, regardless of transcript history.”
  Evidence “Never seed a fresh run ... from the old reading or load history.”

### Concerns

- R-3BX7G yes. The new optional field reaches mixed builds. Checked proto, grid, direct_agent, launch, shared agent
  relay and credentials, durability-and-upgrades, helm sessions and GUI direct_agent contracts and internals.
  Same-version JSON tests should cover both directions. Frozen blobs remain unchanged.
- R-6D400 yes for metadata read from an existing checkpoint. Inspected terminal-host SPEC and contract, agent-host,
  hosts, terminal emulator, running-sessions and durability-and-upgrades. No host frame, client tag, terminal snapshot
  or adoption algorithm changes.
- R-ZM4W8 yes for a same-run reading across supervisor restart. Checked both store contracts, settings-and-preferences
  and durability-and-upgrades. No disk persistence or defaults change. The in-memory checkpoint implication follows from
  SessionMeta use. It is routed through direct_agent and running sessions. No new store dependency.
- R-QMPWJ no newly refused input or moved path. Checked the above running-session rules and supervisor direct_agent
  checkpoint compatibility. Old blobs mean unknown usage.
- R-RDJKN no new fetch or feedback traffic.
- R-C5698 no install, update, Mac bundle or publication effect.
- No CLI or terminal output change. No new connection, credential, trust decision, destructive action or shared
  harness/provider branch.

## Release note

No release note needed.
