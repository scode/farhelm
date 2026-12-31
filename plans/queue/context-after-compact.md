# Show context as soon as manual compaction finishes

## Outcome

When I deliberately run bare `/compact` in a supported direct agent, tell me how much context is in use when it
finishes. Do not make me send a follow-up. Reuse the context meter on the prompt strip and its exact-count hover. One
shared action and display contract, two independent implementations. Use the probes and provider references in the
effort's “Context after compaction”. No extra inference call, no dummy tool call, no hidden chat message or scraping.
Compaction itself can use tokens. No TUI change, no auto-compaction feature, threshold prediction, token billing or
history redesign.

## What the user sees

- Offer Compact in the existing slash menu only on live support. Describe it as “Summarize this conversation to free
  context.” Click the visible row or select it with arrows and Enter. Exact lowercase `/compact` plus Enter runs the
  action if its row has been shown for that draft. Otherwise reveal it and require a fresh choice. Do not auto-activate
  partial matches. Apply this to text pasted into a fresh draft. Recalled, returned, retracted and dictated messages
  remain literal until a first-word edit. Never execute on insertion, restore, dictation, automatic send or replay. Keep
  deliberate agent picks and ordinary submitted prompts literal. No arguments, whitespace variants, attachments or
  recordings on the action. Tab fills, Escape dismisses. Respect IME, focus and stale-menu rules. Treat an unavailable
  previously picked action as unavailable. Keep other slash behavior including Antigravity's own agent command.
- Accept only while connected, ready and idle with no outstanding prompt, queue, setting, permission, form, clear,
  unknown or active background work or compact. Include optional forms even when minimized, uploads and staged next-turn
  settings. Explain how to use a pending choice first. Recheck at the supervisor. Explain a refusal and keep the draft.
  No silent conversion to a prompt. On acceptance consume only the unchanged command. Keep any subsequent edits. Show
  “Compacting…” in the normal activity area while working. From submission until resolution keep editing available but
  refuse another Compact, Clear, setting changes, sends, steering and Queue including shortcuts. Keep drafts,
  attachments and audio. Recheck dictation readiness, never auto-submit later. Only the conversation being compacted
  pauses submissions. Other sessions stay independent. Leave harness subagent communication alone. Keep Stop and real
  requests usable. No automatic retry. Show one accessible outcome near the editor even while scrolled up. For example,
  “Conversation compacted.” Give concrete failures and a safe next step. If uncertain, say it may have compacted and
  offer recovery rather than a blind retry. No fake exchange, Up entry, empty Turn complete or blank bullet. Treat
  forwarding the command as deliberate input just like Clear, even on later refusal. Clear the blocked mark, withdraw a
  pending grace-period alert and reset billed-host idle time. Local refusal and meter updates do not forward input.
  Preserve separate key and click handling inside a waiting pane.
- Keep previous context until the operation starts. While busy hide the stale meter. On success publish the new reading
  by the time the operation settles, even when idle. Retain the existing eight segments, colors, fit and frozen-hover
  policy. Budget for `Context ~100%`. Withdraw stale help on start. Mark an estimate as `Context ~13%` with hover and
  accessible text “Estimated context · 34,498 of 258,400 tokens”. For Claude add “Based on Claude’s effective context
  window.” Show the same estimate treatment on subsequent Claude samples. If the operation succeeded but the reading is
  missing, say “Conversation compacted. Context usage unavailable.” and leave the meter absent. Do not restore an old
  percentage after uncertain failure. Ordinary valid reports resume the usual display. A preflight refusal changes
  nothing.
- Antigravity remains on its normal usage stream with its own slash command and no extra requests. Its report describes
  the summary call. Do not claim a refreshed reading. Keep missing or ambiguous sources out of the new behavior.

## Implementation sequence

Use cohesive PRs, including tests, specs and enforcement references with each behavior. Each step leaves a working
build. Start with the shared plumbing, then one PR for each adapter where tractable. No placeholder command for
unsupported hosts.

1. Give the desktop a capability on current session metadata, a distinct Compact viewer input with bounded request ID
   and expected run and conversation, no text, a correlated visible operation state and resolution/refusal and a reading
   source alongside the existing checked pair. Use the existing request, ordering, activity and snapshot machinery where
   possible. Never overload NewConversation, pass agent text as a control or let one viewer consume another's draft.
   Target the same current conversation and run, with stale-target protection. Add the helm–supervisor protocol bump for
   incompatible wire changes and update all exhaustive consumers including attention and service relay. Apply bounds,
   decode, same-event ordering, tracking and snapshot parity. Keep optional readings expendable before settings. Use
   existing strip and slash rendering, timing and action guards. Keep capabilities in adapters. No shared harness
   switches.
2. In the Codex driver request `thread/compact/start` once on the confirmed root. Require supported public RPC and
   responder capability/version evidence. Acknowledge neither success nor a normal prompt from the empty result. Track
   the dedicated turn from turn/started, then matching contextCompaction item start, token event, matching item
   completion and successful turn/completed. Respect the documented
   [app-server lifecycle](https://developers.openai.com/codex/app-server/) and check
   [OpenAI's implementation](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/core/src/compact.rs#L478) and
   [usage estimate](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/core/src/session/mod.rs#L6454-L6478) for
   the estimate. Require unambiguous root, active turn, effective model and operation, no gap or competing turn. Without
   exclusive attribution withhold the reading. Exclude concurrent goals and unsolicited turns. Allow a fresh estimate
   only inside that interval. Require one positive signed last.totalTokens within the same report's positive
   modelContextWindow, zero input, cached input, cache writes where present, output and reasoning. Reject inconsistent,
   overlapping, multiple, ambiguous or missing evidence including synthetic fill, overflow, stale IDs and failed or
   interrupted turns. Never take the cumulative total. Stage just the eligible candidate until success. Check pinned
   source for synthetic increments even below capacity. Require the dedicated successful replacement path, never
   identify by arithmetic alone. Compare the source as well as counts for deduplication. No general relaxation of normal
   input-plus-output checks. If the shape or attribution cannot be justified, withhold the estimate. Do not disturb
   actual usage outside this narrow exception, turn ownership, deferred settings, pending starts, goals, approvals,
   child filtering or prompt delivery.
3. In Claude use the existing [TypeScript SDK](https://code.claude.com/docs/en/agent-sdk/typescript), live query and
   adapter. Publish and pin claude-v2.mjs with a new filename and digest via pi_extension.rs and service launch.
   Preserve v1 bytes, fixtures and adoption. Select the decoder by the running version. Test coexistence, collision,
   service selection and both adapter versions. Check initialization and commands_changed for a unique built-in compact,
   like clear. Recheck before dispatch. Only the distinct operation sends the fixed SDK command `/compact` without
   client_composed, with a fresh UUID. No user text interpolation, alias, custom command or arguments. Keep every
   ordinary SendPrompt literal. Verify current root, manual compact_boundary and matching successful command result with
   local_command, is_error false and input identity even with no assistant turn. Advance the result sequence. Do not
   confuse the boundary UUID with the input ID. Never misclassify auto, child, background, replayed, partial, error or
   stale events. Do not expose a summary or intermediate SDK messages as new user input. Never rerun on missing
   evidence. Use `getContextUsage({detail:"summary"})` on that same live query after success. Use totalTokens and
   rawMaxTokens from that answer only when the returned model matches the effective model. Do not use pre_tokens,
   post_tokens, rounded percentage, account quota or full category-count requests. Also reuse the existing startup
   summary and refresh after ordinary successful root results so the new Claude reading cannot stay stuck at its
   post-compact value. No polling. Serialize or coalesce outstanding reads, bound the wait and discard late answers by
   run, conversation, model and turn generation. Do not block SDK callbacks, approvals or later turns on a hung read.
   Keep only necessary typed fields on the private adapter wire. Feature-detect the supported summary API and version.
   Preserve running older adapters through adoption with the action unavailable. No upgrade of the user's installation.

### Recovery and tests

Persist identity, dispatch position, deadline, adapter version and minimal evidence. Replay before deadlines. Keep
unknown status until resolved. If output is lost from a ready Claude Query, withdraw Restart even on resume. Explain
Stop or Replace. Preserve reset and permission safeguards. A summary timeout drops only the reading. Test actual host
adoption at each boundary and earlier format fixtures. Extend the write-ahead and checkpoint paths for new durable
state. Reconcile the operation on re-adoption from ordered evidence without re-executing. Resolve gaps and uncertain
completion explicitly, never guess from idle. Invalidate candidates on disconnect from the agent, gap, Stop, model
change, clear, replacement or restart. Preserve current conversation ID, resume target, visible history, permissions,
pending input and status semantics outside manual compaction. A viewer reconnect rehydrates current state from the
supervisor. Do not keep an unverified estimate. If an operation loses its terminal signal, allow bounded recovery with
explicit uncertainty instead of leaving the user waiting forever. Preserve the supported older checkpoint formats and
existing agent hosts.

Run recorded focused tests with fake providers and real desktop input. Assert ordered outbound requests and no extra
model turn, tool, prompt or automatic retry. Exercise refusal, stale capability, exact text vs partial matches, picks,
paste and recall, alert and idle clock effects, multiple viewers, Ctrl+Enter and Enter while busy, cancellation, late
replies, timeout, lost output, supervisor adoption before/after each effect, unsupported adapters, changed model, clear,
reconnect and superseded turns. Test successful and missing estimates, no stale meter, narrow strip, hover,
accessibility and frozen hover through update. Include sanitized event fixtures matching the effort's observed ordering.
Test that ordinary Codex synthetic fills still clear the reading, child and unrelated updates never supply it, the
Claude summary never counts categories, the command never leaks into the next input and Antigravity sends nothing extra.
Exercise the protocol bump, mixed versions and bounds. Run the adapter tests, targeted Rust tests, static checks and
relevant platform checks per AGENTS.md. No live installation changes or real vendor tests as a default gate.

## Execution

Start in the checkout the session began in. Confirm its nearest worktree or jj workspace belongs to scode/farhelm before
writing anything. Stop on mismatch. Use repository-relative paths. Resolve log.md under the directory from
`cargo xtask records path plan/context-after-compact`. Immediately use agent-resumeable there, reading the existing log
in full and reconciling the claim, open PRs and latest decisions before continuing. Follow `plans/.agents/executing.md`,
"Executing one plan", including its independent resume check.

### Resource checks

After resume and before delegation use the scode-build-goal skill's scripts/watchdog resolved with realpath. Place
farhelm-plan-context-after-compact-watchdog.json in the executing checkout's parent directory outside the record. Sample
every 60 seconds with a --path for the checkout, home, system temporary directory, status directory and session scratch.
Restart the sampler with additional paths for worktrees and build directories on other filesystems. Use the default
alerts for less than 5 GiB free (a quarter of smaller volumes) or under both 10% and 20 GiB, and available memory
including cgroups below both 10% and 4 GiB. Expect a further alert on each quarter lost and on recovery. Record all
handles and paths in the log.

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

### Delivery

Work in no-workhorse mode. Never load or follow scode-galaxy-brain or scode-model-routing. No delegation to weaker
models or lower effort. The resume, blocked-question and report readers, spec review and wording review required under
`plans/AGENTS.md`, "Sub-agents this file requires", and the designated PR review are exempt. Use separate workspaces for
concurrent writers. Use scode-harness-shellout for unavailable native reviewers.

Before any substantial departure or another round of repeated corrective reviews, give an independent fresh reader the
request, decisions, outline, diff, proposed change, reason and simpler alternative ruled out. Name a private findings
file and give this charter.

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

Remove unjustified complexity. Keep helpers within the outline and have them flag unapproved dependencies without
building them. Record consequential decisions with alternatives as DECISION in the log. Never ask in conversation.
Settle routine choices and log them. If scope, weaker guarantees, required evidence or authorization needs a decision,
finish independent work then block under step 10. Reviews do not authorize changes. Put follow-ups in the report.

Use jjstack on main@origin or this plan's resumed stack, per step 6. Use bookmarks
`plan/context-after-compact/<nn>-<short-name>`. Correct the original PR even on resume. Follow step 9 before each push.
Keep PRs draft through delivery. Never mark ready or merge. Do not edit plans, website docs or screenshot scenarios.
Follow AGENTS.md for validation, commits and changelog. Remove the covered TODO in the final code PR.

Before finishing each PR require one fresh-context Opus High reviewer. Supply the range, goal, private findings path and
verbatim test-authoring checklist where applicable. Review correctness, unhandled cases, invariants, acceptance
criteria, design fit, simpler approaches and idiomatic code. Write findings in descending severity with file, quoted
code, issue and smallest fix. Edit nothing else or VCS state. Address findings before proceeding.

Finish when every draft exists, meets the goal and latest Decisions and passes review. Complete step 11 for the whole
stack and delivery. Report what you learned, what each harness could report and whether to revisit Antigravity. Leave
the brief, Status, direction, decisions, Review of context-after-compact and new TODOs to plan review.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- R-QDBET, R-5HAG9, R-48XTJ: policy in Rust, SDK in the host adapter and per-harness decisions in the adapters.
- R-Y8JWQ, R-HECB1, R-MG4R6, R-77XBE, R-7KWMV, R-6A50T: version mismatches refuse, checked limits, snapshots and live
  events agree.
- R-PS4ZX, R-650Q4, R-KMFRF, R-2G0T3: bounded replay and durable identity. Preserve old adoption.
- R-CFPB4, R-BWGME, R-119V8: compaction keeps the conversation. Clear still opens a fresh one.
- R-A6JEC, R-3CZP5, R-FW5K0, R-VMD4Q: preserve trust, consent, model identity, mode and request handling.
- R-JWP00, R-D4659: cross-session prompting is disabled. Leave it disabled and out of scope.
- R-HCKBW, R-QEZRK, R-S4ME6, R-ACCKR, R-27FD6: no unintended prompts or stale actions. Preserve editor, queue, stop and
  recall contracts.
- R-0GZCQ, R-TA0BV, R-A2BX8, R-KGEXY: actionable failures, immutable versioned assets and compatibility.
- R-F8PMQ, R-P2EH0, R-CZFGC, R-A70GF, R-48NJ4, R-DBDAA: preserve literal recall, presented arrow picks, focus, catch-up
  and draft revisions.
- R-AM9XZ, R-3WY57, R-R1Z4Y: metadata alone never counts as work or changes timing.

- R-R6TZG, R-07RYQ, R-TVR0D, R-67S0N, R-VE9DD: accessible, escaped text and real text layout tests.
- R-N40W8, R-G9KB0, R-YT23K, R-NDD3T, R-4WQD3: preserve requests, menu readiness, session status and last activity.
- R-S6GA7, R-RRTQ6, R-VVYHG, R-0HQSX, R-02TNB, R-00SKY, R-7ZG3F, R-G7KCV: accepted work belongs to the server. Preserve
  bounded output, offsets, gaps and checkpoint recovery.
- R-FWH6F, R-93YG7, R-D5TWK, R-JQ5EK, R-04E0J, R-072SE, R-ADNGT, R-D2MYX: keep Codex identity, launch, gateway, goal
  consent, child requests and settings independent.
- R-F64VS, R-SMCM7, R-4DGJ9, R-KJ5VF, R-BN9KY: keep rule changes narrow and bounded. Use the same operation for keys and
  clicks.
- R-5MTN3, R-AF6SM, R-KMQPJ, R-GHG95, R-BHMV9, R-62WE3: preserve shared types, version checks and compatibility tests.

- R-8F135, R-07KG1, R-BXCXR, R-W3HK1, R-4DZA6, R-1RGP7, R-X5BBH, R-069ZK: preserve frame limits, ordered relay and
  exhaustive round trips.
- R-0776A, R-7H7DZ, R-JS9B1, R-5V0X2, R-3SF5E: refuse wire skew at handshake without compatibility shims.
- R-5519D, R-4EKRW, R-5CS5T, R-FZ8NX, R-7J8AC, R-W79B6: preserve old storage and adoption contracts.
- R-CR9TC, R-HADPJ, R-FTVTY, R-QNCX4, R-4TAK1, R-05KGH: preserve write ordering, recovery deadlines and transcript
  limits.
- R-83Q6H, R-F3C0Y, R-9GVWJ, R-ZD671, R-6TQQR: preserve launch checks, folder trust and immutable host files.
- R-KYSGE, R-7Q1B1, R-4WW0S, R-44AXK: keep existing overlays, timing, status and measured layout.

### Must change

Update the summary, detail, enforcement tests, adjacent comments, product and module histories with each corresponding
implementation. The maintainer approved the command, pause in sending, Codex display exception, ongoing Claude readings
and attention behavior on 2026-12-31. Preserve the approved wording below. The remaining edits follow from those
decisions.

- R-K9N6P in INTERNALS.md. After “The field meanings for this calculation may rely on OpenAI's public implementation”
  add “For display only, Codex may also use the recomputed estimate reported inside a verified manual compaction, with
  the window from that report. The meaning and ordering of those fields may rely on OpenAI's public implementation.”
  Keep “No other exception follows.” In detail change “Except for the Codex display calculation above” to “Except for
  the Codex display calculations above”.
- R-GB1W8 in supervisor direct_agent/CONTRACT.md. Qualify “Otherwise clear the reading” and “Never buffer a report for
  later confirmation” only for the approved Codex case. “Stage a single recomputed estimate during a matching manual
  compaction item. Publish it only after that item and its dedicated root turn succeed. Drop it on any ambiguity.” Add
  the exact count, attribution and invalidation rules above. ACP stays unchanged.
- R-3VV6W in CONTRACT/direct-agents.md. Extend “Codex shows the latest call's token count as a proxy for context used”
  with “After a verified manual compaction Codex can show its reported estimate. Claude can show the SDK estimate
  against its effective window. Mark these readings as estimates.” Keep no totals or compaction marker. Specify the
  display and fallback above.
- R-QHC43 and R-51AQN. Extend “built-ins (`/model`, `/effort`, `/permission`, `/clear`)” and qualify “Completed
  built-ins allow only trailing spaces.” “Offer bare /compact as a separate action where supported. Run it only on an
  explicit interactive choice. Leave ordinary prompts literal.” “Require an idle conversation without pending settings,
  requests, forms, messages, attachments, recording or other work. Accept an explicit pick or Enter on exactly /compact
  after the choice is visible. No trailing spaces. Do not run automatically.” Add the stale and failure cases above.
- R-ACCKR preserves “Send both kinds of prompt literally with client_composed: true”. Add “Only a separate manual
  compact action may send the fixed built-in /compact without that flag. Never convert a submitted prompt into this
  action.” Keep the independent clear path.
- R-ATSYP, R-H7VBZ, R-P8XKC and R-ACCKR. Qualify “except while `/clear` opens a conversation”, “Enter steers the running
  turn. Queue or Ctrl+Enter waits for a new turn”, “Send any other text as typed” and “Otherwise prompts the agent
  cannot take yet wait in one queue in arrival order”. “During manual compaction keep editing available but refuse
  desktop sends, steering and Queue before submission. Explain the wait and retain drafts, files and recordings.”
  Qualify “A nonblocking form leaves slash commands available.” R-QHC43 excludes manual Compact while a nonblocking form
  is open. R-51AQN adds the exact command and deliberate selection rules above.
- R-KAMR0, R-8XZ82 and R-X79PX. Replace “or clearing the conversation counts” with “or requesting a clear or manual
  compaction counts”. Under R-QFDQ8 change “`stop` and `new_conversation` count” to “`stop`, `new_conversation` and
  `compact` count”. Follow existing idle accounting.
- R-P2FZ3, R-0STE1 and R-F20D9. Qualify “a normal stop known to have had neither work nor reply leaves a quiet
  `Turn complete` row”, “A ready agent is idle here when no turn or confirmed background work is running” and “Measure
  `Context 100%`”. Show Compacting even with no ordinary turn. Skip empty completion rows and measure the widest
  estimate label. No new activity for passive reads.
- R-G9FHQ. Extend “For a live permission setting, or a `/clear` that would change permissions, an early Enter only
  reveals the choice.” “An early Enter on manual Compact only reveals the choice.” Keep existing presented arrow-pick
  rules.
- R-YC4WY and R-S4ME6. Qualify “never causes Waiting or holds up input” and “A child permission request and a
  nonblocking form leave steering, Queue and new root turns available”. “An outstanding form prevents starting manual
  compaction. A form or child request arriving during compaction remains actionable without enabling sends.” Hide Queue
  and steering hints until resolved.
- R-N0Z5E. Extend “Otherwise it reads Running while it starts, has a root turn open or has confirmed background work,
  and Idle at rest.” “An accepted manual compaction counts as running work even without a prompt turn. Waiting still
  takes precedence. A passive context reading alone adds no work.” Preserve R-R1Z4Y sampling and normal Stop safeguards.
- R-BWGME. Before “When no such condition holds, the runtime asks the agent for a new conversation” add “Refuse a clear
  while manual compaction is unresolved.” Keep Claude's lost-output restriction.
- R-A9FF3. Inventory claude-v2.mjs beside claude-v1.mjs.
- R-AE47K. Advance write format 16 to the next format, extend the Codex range and reject new fields in old formats.
  Claim adoption fixtures and the new adapter and test in module manifests as needed.
- R-MG4R6, R-6A50T, R-HCKBW, R-650Q4, R-ZE9PQ and R-PS4ZX: extend current metadata, viewer operations and checkpoint
  version rules. Exclude Compact from ID-less refusals. Correlate refusals only to the initiating viewer and bound the
  largest pair plus longest source tag as a unit. Supply current operation state on attach. Keep operation events and
  viewer refusals out of transcript replay. Omit readings while compacting. Include the source with every estimate. Add
  the exact capability, compact operation, observed state, optional estimate source, replay and omission behavior above.
  Add product and adapter rules for the new operation where no rule exists. Mint new IDs at implementation.

  Update “Any other refused input that is neither a prompt nor a question response has no ID to name” and “the clear
  when it was one” to identify compact refusals by request ID too. Extend “The snapshot's metadata supplies the current
  run's context reading” with the source and operation state. Change “cancels and conversation clears” to “cancels,
  conversation clears and manual compactions”, “largest pair” to “largest pair with the longest source tag” and keep
  “Checkpoints stay under the 16 MiB slot” inclusive of the operation.

### Concern checks

- R-3BX7G applies. Check proto, direct-agent stream, helm session list, relay, launch and durability contracts. Change
  the protocol version and test skew.
- R-6D400 and R-QMPWJ apply to adoption. Check running sessions, terminal-host, agent-host and supervisor direct-agent
  contracts. Preserve host wire and prior adapter bytes.
- R-ZM4W8 applies to checkpoint storage. Check durability and supervisor recovery. No settings or database changes.
- R-RDJKN and R-C5698 do not apply. No website fetch, package or installer change.

Wire changes require a protocol bump. Preserve stored checkpoints, running hosts and adapter versions. No installation
or auth change, new provider, external service, permissions grant, credential or website change. The explicit action
asks the current harness to summarize and may incur its usual cost. Keep it exclusive and visible until resolved. No
hidden agent turn. Follow step 11 in plans/.agents/executing.md and .agents/spec-compliance-review.md “Repeating a
review”. Block on any unlisted change requiring the maintainer.

## Release note

No release note needed.
