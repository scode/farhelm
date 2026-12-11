# Clear queued prompts in ACP sessions

## Original request

**Make `/clear` in ACP sessions clear queued prompts.** Follow up on `acp-slash-commands` (#5279, #5280, #5281) so
`/clear` clears queued prompts instead of refusing or letting them slip into the new conversation. Why it was not done
in that plan: the plan itself explicitly specified refusing `/clear` on the supervisor while prompts are queued
(`R-BWGME`, `crates/farhelm-supervisor/src/direct_agent/acp.rs::new_conversation_refusal`), on the rationale that a
queued prompt belongs to the conversation the user is looking at and clearing under it would drop it or send it into a
fresh conversation that lacks its context. Separately, the desktop app holds its own local prompt queue
(`DirectAgentView::queued` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`) apart from the supervisor's queue
(`AcpState::queued`), and `run_slash` sends `DirectAgentInput::NewConversation` without checking or clearing
`self.queued`, so if a turn ends right as `/clear` goes out, a locally queued prompt can flush straight into the new
conversation. Handle both queues coherently (and settle whether a refused or failed `/clear` preserves or drops queued
prompts).

## Goal and decisions

Plan slug `acp-clear-queue`. Discard prompts that were waiting before Farhelm's built-in `/clear`. Never start an old
queued prompt in the conversation it opens.

Discard waiting work even if starting the new conversation is refused or fails. Show that in the existing menu row
(“Discard queued prompts and start a new conversation if idle”) and report discarded prompts including their attachments
without claiming a new conversation started. No new confirmation. Uploaded files stay on the host, and chips still in
the editor stay there.

- Leave both queues and the draft alone on the usual local refusal, including startup or reconnect. On dispatch discard
  the local queue synchronously before the next stream update can flush it. The supervisor discards its queue when it
  processes that input on a ready run, including during a turn, an unanswered permission or settings request, or another
  clear. Those conditions still prevent a new conversation. No cancelling a turn, answering a question or deferring a
  conversation reset. Each deliberate subsequent clear has its own cutoff.
- This is a destructive action at each end, without a distributed transaction. A disconnect, stale attachment or outer
  input refusal can keep the command from reaching the driver. In that case the local discard still stands and the host
  may still send work in the old conversation. Before the host accepts the checkpoint, ordinary recovery from an older
  checkpoint can also undo the host-side action. No retry on a guess.
- Prompts already taken for delivery to the agent are beyond recall. A prompt shown as `sending…` may already be among
  those, or still held at the supervisor. Keep the one-in-flight gate until the ordinary echo or snapshot settles it.
  For a send predating a dispatched clear, if a reattach shows neither sent nor held, name it as uncertain in the
  existing note without putting it back into the draft. No prompt is resent. The normal fate of a later send is
  unchanged, including recovery after a dropped connection.
- Later prompts stay in order and follow whichever conversation the clear leaves, subject to the existing disconnect,
  failure and shutdown rules. No second purge on the agent's answer, after a restart or on a new snapshot. Preserve the
  fresh-conversation setup, permission and configuration guards, captured conversation, ready cue, attachments and rules
  for a failed or lost conversation, except for the intentional prior discard.

Keep the current queue locations for this fix. The separate Immediate item about moving the queues to the helm is
outside this plan. Leave that item in place.

## Implementation outline and checks

Build one cohesive PR. Reuse the ordered, attachment-bound `DirectAgentInput::NewConversation`, existing driver effects,
snapshot, immediate checkpoint and reconnect paths. The changed meaning of the input warrants a protocol bump and pin
update so older peers cannot silently disagree. No new message or durable format. Update the governing rules and their
history with this PR and remove this TODO. Under `AGENTS.md`, “Changelog fragments”, amend
`releasing/changelog.d/antigravity-acp.md` while that work is unreleased. Correct the current caveat that a queue
prevents the clear.

- In the direct-agent desktop view's `run_slash` dispatch only, distinguish the built-in from an agent row with the same
  name. Keep slash parsing, keyboard precedence, draft bookkeeping, jump and chips. A stale menu choice cannot run the
  destructive command. If the user picked an agent’s own `/clear`, including by Tab completion, and the agent withdraws
  it or the menu can no longer fit, refuse the fallback to the built-in while that pick stands. Use the menu’s existing
  row identity (`slash.highlighted`) even when `slash_shown_open` returns nothing. Say the choice is no longer shown and
  ask the user to choose again. An explicit edit, new choice or dismissal ends that stale pick. Clear the queue,
  including attachments on those entries, and any active history walk of it. Mark an outstanding send for the single
  recovery exception above with a flag on `Sending` read by `settle_stale`. Use a compact, non-focusing note beside the
  editor with a count of local discards including attachments. Reuse the direct surface's compact warning rendering if
  present and keep its state and IDs independent of an uncertain-send or upload warning. A note among scrolling
  transcript rows can disappear behind the attachment strip. Do not build another notification system. Do not claim a
  host discard based on local dispatch. Tell the user the command discards waiting prompts at the agent on receipt. Keep
  this local note visible across any immediate stream refresh.
- Remove just the queued-prompts veto in `AcpDriver::new_conversation_refusal`. In the same driver input step discard
  older pending entries, never the initial launch prompt or write-ahead intents, and issue a count notice for a nonempty
  discard. Exclude starting, failed and ended runs. If another guard prevents starting a fresh conversation, distinguish
  an actual partial success (“Discarded 2 queued prompts at the agent. The agent is still working. The conversation
  stays open.”) from a plain refusal. Return accepted effects for the partial success so `Core::on_input` applies them
  and requests the checkpoint. Do not mutate on an error. Preserve all other refusal paths.
- A snapshot's held rows have no live removal event except delivery. On a nonempty supervisor discard, use
  `sync_viewers` and the existing runtime receiver replacement under the state lock to refresh those rows and release
  the send gate via an authoritative snapshot, including when the conversation stays. This refresh alone never resets
  transcript, capture, phase or turn. Preserve the existing reset once a valid new conversation is named. Keep the
  desktop disclosure and host counts visible on an immediate successful switch. If needed, carry just the counts
  transiently in the runtime while awaiting a valid new identity, including another discard while waiting. Emit the
  totals in the fresh transcript without old text. No guarantee beyond ordinary retention or runtime replacement. Update
  the stream detach reason to cover a queue refresh. Do not introduce a general acknowledgment protocol or parse warning
  prose.
- Make notices accessible and escape any host text. On a live core replacement where the discard may predate checkpoint
  acceptance, warn that prompts may still go and advise checking the current queue before trying again. Cover
  discard-only success too. Removing a prompt creates no outgoing intent and does not count as a lost queued addition.
  Reuse checkpoint acceptance bookkeeping with transient evidence of that change. No new durable fields or certainty
  after process restart. Never instruct the user to repeat a destructive action blindly. Keep existing host checkpoint
  and stop behavior.
- Update “Send prompts” and “Slash commands” in `website/src/content/docs/docs/using/work-in-a-session.mdx`, including
  automatic delivery, holds, uncertain sends and refusal. Clarify in the sibling `session-list.mdx` that sending the
  command counts even on partial success. Keep Escape and Ctrl+C independent. Do not broaden into other commands,
  terminal sessions, per-harness dispatch or host file deletion.
- Include `crates/farhelm-proto/src/lib.rs` in the paths for the version bump. Update comments on `NewConversation`,
  `queued_prompts`, runtime attach, viewer synchronization, refusal and editor recovery. Cite rule IDs for cross-module
  promises. Test that a local refusal with an existing warning preserves the draft and queue and that a second discard
  before an immediate switch stays visible.
- Extend existing deterministic ACP driver, runtime and desktop tests. Exercise restored idle state with a nonempty
  queue (the case the current refusal test constructs), busy and waiting partial success, ordinary refusal, repeated
  clear, success and failed opening, output loss, live replacement before and after a discard-only checkpoint, prompt
  and attachment counts after an immediate switch, adoption during clear, no launch prompt replay and no later prompt
  accidentally erased. Assert exact delivered prompts, attachments and target conversation, snapshot and viewer changes,
  warning visibility, unchanged active turn and permission request. Include the desktop turn-finish race, reconnect
  settling a pending send, stale held rows, later prompts with identical text, disabled clear, the advertised namesake
  both withdrawn and still available but hidden after Tab, and retained chips. Check the actual truncated menu
  description and combined layout in a short window when chips, warnings or a question use up the menu’s space. Check
  the uncertainty note against a concurrent upload warning, keyboard focus and the later draft. Use existing fake-agent
  coverage where useful. Check the version pin and mismatched hello, existing checkpoint goldens and the edited docs.
  Follow repository validation and test-authoring instructions, with no real vendor turns.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/acp-clear-queue` (`plans/.agents/outside-files.md`, "Files outside the repository").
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
`farhelm-plan-acp-clear-queue-watchdog.json` in the parent of the executing checkout as the status file, outside the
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
per step 6. Use `plan/acp-clear-queue/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold corrections into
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

- R-STXSN Product behavior governs module rules.
- R-SMCM7 Preserve confirmed decisions except as approved here.
- R-F64VS Raise conflicts with confirmed decisions before execution.
- R-4DGJ9 Update all dependent contracts with the agreed change.
- R-48XTJ Keep per-harness dispatch in its existing home.
- R-S6GA7 Viewer loss cannot interrupt accepted server work.
- R-CWTPV Keep execution on the server-owned runtime.
- R-KJ5VF Typed and menu-driven built-ins share a dispatch path.
- R-0GZCQ Explain partial success and how to try the reset again.
- R-569FE Warn about discarded work, including the command's menu description.
- R-BN9KY Never interpret host warning text as a receipt.
- R-B9WN9 Leave ordinary terminal input alone.
- R-P2FZ3 Keep the local terminal-styled interface.
- R-0STE1 A queue refresh alone does not restart the ready cue.
- R-N40W8 Keep an open question and its offered option IDs.
- R-ATSYP Keep order and Escape handling for prompts that remain.
- R-QHC43 Keep slash parsing, focus, model and effort semantics.
- R-TVR0D Escape all displayed host text, including accessible names.
- R-RRTQ6 Live turns survive supervisor replacement.
- R-VVYHG Preserve bounded transcript and gap markers.
- R-0HQSX Leave a closed run's transcript and status available.
- R-JE2Q9 The launch prompt remains the first turn.
- R-CGZ9J Preserve Waiting status and native capture.
- R-X38P6 Preserve Guarded.
- R-C30Z4 Keep launch instructions on the fresh conversation.
- R-7SXR6 Mid-turn prompts still preserve running commands.
- R-KAMR0 Keep the ordinary blocked-mark effect of this input.
- R-ECBZT A still-open permission keeps Waiting.
- R-NDD3T A queue refresh leaves phase and turn alone.
- R-2FVZK Base recovery on host evidence.
- R-7H7DZ Reject an incompatible peer with a useful error.
- R-HECB1 An older protocol requires an update.
- R-JS9B1 Exchange only the greeting across versions.
- R-5V0X2 No message compatibility shims or cross-version decoding tests.
- R-5519D Supervisor restart leaves the agent running.
- R-FZ8NX Keep stored-state compatibility distinct from protocol compatibility.
- R-7J8AC Confine deliberate loss to the agreed prompts.
- R-W79B6 Disclose loss before approval.
- R-PGWZB Keep editor chips for the next prompt.
- R-A24HN Never delete uploaded files on a clear.
- R-FSQB0 Ongoing uploads complete normally.
- R-EDBS2 Keep upload failures visible and account for dropped attachments.
- R-R6TZG Make discard and refusal feedback accessible.
- R-Y35VV Keep menu, ask bar and editor key precedence.
- R-RBT5F Preserve later drafts, caret and focus on refresh.
- R-9K1CK Do not activate on repeated or composing Enter.
- R-07RYQ Escape all host text outside terminal grids.
- R-HTCR3 Refresh only the affected direct-agent stream.
- R-PT9X1 Keep the existing whole-window reset.
- R-2N7QS Never carry per-action recovery across a window reset.
- R-KD04V Add no persistence for unsaved drafts.
- R-G9KB0 Apply the choice shown, never a different command.
- R-QH32R Refuse a stale pick before it can trigger a discard.
- R-RSRBF Rebuild from the bounded snapshot.
- R-H4XZZ Update capture only on a valid new conversation.
- R-3XDE5 No new Restart offer on discard.
- R-Y27QW Never discard the launch prompt.
- R-158VX Keep setup failure distinct from a busy session.
- R-CQ5K5 A displaced viewer cannot clear the winner's queue.
- R-25MYT No waiting on a viewer to read feedback.
- R-4KZ61 Keep ordinary reattachment behavior.
- R-A2BX8 Preserve live-session input contracts.
- R-SNEXS Leave host compatibility and goldens intact.
- R-AF6SM Reject incompatible protocols before transfer.
- R-KMQPJ Explain the mismatch at connect.
- R-BHMV9 Bump for the semantic change even with identical bytes.
- R-1RGP7 Preserve backpressure and the existing bound on refusal warnings.
- R-PSX9S Retain detach codes and accurate reasons.
- R-W3HK1 Keep the same tagged frame and relay.
- R-77XBE Keep strict decode bounds.
- R-7KWMV Preserve all prompt, event and snapshot size limits.
- R-MQ6EB Discard only attachment references, preserving path limits.
- R-MG4R6 Keep the phase and stream vendor neutral.
- R-N0Z5E Keep running and waiting states, with a true idle clear staying idle.
- R-AE47K Read old checkpoints and leave goldens untouched.
- R-PS4ZX Retain the queue, checkpoint and input bounds.
- R-650Q4 Preserve write-ahead ordering and input positions.
- R-2G0T3 Keep permission recovery and output gap behavior.
- R-A6JEC Keep settings, instructions and capture rules.
- R-3CZP5 Preserve the YOLO latch and keep Guarded failures closed.
- R-HCKBW Ordinary refusals warn and do not detach. Ownership remains locked through input.
- R-CR9TC The driver owns protocol decisions.
- R-QNCX4 Prompt a checkpoint immediately on accepted discard, in order.
- R-FTVTY Keep frozen checkpoint fields unchanged.
- R-K32D7 Commit actual captured identity for Restart.
- R-4TAK1 Leave orderly stop without a final checkpoint.
- R-CZFGC Preserve inert and reconnect handling.
- R-48NJ4 Start a replacement attachment with its own single snapshot.
- R-67S0N Escape uncertain prompt text and accessible names.
- R-P8XKC Multiline or leading-space commands stay ordinary prompts.
- R-F20D9 Preserve normal queue, sending and ready display.
- R-89Q4W Keep the one-in-flight gate until echo or snapshot evidence.
- R-DBDAA Leave Escape and Ctrl+C independent of clear.
- R-Q76YA Follow newest rows on dispatch. A snapshot alone does not change following.
- R-K1HWE Preserve permission guard timing and rendered option IDs.
- R-1S9PD Preserve attachment accounting and editor chips.
- R-F8PMQ Keep per-session drafts and chips.
- R-W4Y0S Preserve fold choices on refresh.
- R-N05K3 Use GPUI's seeded scheduler in tests.
- R-HSMRA Use ordered fake channels and executor timers.
- R-T7BJX Park outside window updates and render before assertions.
- R-BHA03 Render untrusted strings through the host text component.
- R-N9C6S Use HostSentence for mixed notices.
- R-GHG95 No additive-field exemption for incompatible behavior.
- R-62WE3 Do not change a shipped protocol's semantics in place.
- R-BXCXR Preserve coverage of each message variant.
- R-PXT0D Maintain ordered input, with no guessed resend.
- R-JWP00 Keep agent prompt delivery disabled.
- R-E4NJS Introduce no prompt receipt store.
- R-QDBET — Keep the implementation in the Rust workspace.
- R-5HAG9 — Keep the desktop runtime Rust-only.
- R-PKF9T — Retain one owning helm.
- R-KT45S — Confine the action to the selected host.
- R-765KA — State narrow exceptions where they apply.
- R-Y06B7 — Supervisor owns the host queue.
- R-D81RN — No authoritative queue in the helm.
- R-GQR9N — A disconnect alone never clears a session.
- R-VVQ91 — Preserve durable captured identity.
- R-MSEN9 — No change to destructive confirmations.
- R-9BG71 — No bypass of lifecycle preconditions.
- R-CR7XB — No additional skipped confirmations.
- R-8XZ82 — Forwarded clear input still counts as attention.
- R-5TEBF — Preserve protocol-derived waiting.
- R-5SAXR — No spurious turn-finished cue.
- R-X5DJ0 — Keep existing skew labels.
- R-HADPJ — Leave unreadable hosts untouched.
- R-02TNB — Checkpoints remain opaque to the host.
- R-7ZG3F — Only an accepted checkpoint replaces the previous one.
- R-00SKY — Resume at the accepted offset.
- R-2EFTN — Never revoke input accepted by the agent host.
- R-D5JYH — Preserve the agent host's permanent protocol.
- R-3SF5E — Return actual versions on mismatch.
- R-AR0S4 — Retain uploads until session deletion.
- R-4DZA6 — Keep whole-frame relay and tag-only inspection.
- R-9Z1BY — The helm owns flow control.
- R-G31KT — No pause-related event drops.
- R-GTBE3 — Keep one direct stream.
- R-FCWQN — Keep the reconnect ladder.
- R-NVPBC — Reattach after ordinary replacement.
- R-7KPFS — Keep host text typed.
- R-3K9DF — Keep raw operational values separate.
- R-V21EK — Isolate direction.
- R-WZMRH — Keep the stream model in the view.

### Must change in the implementation PR

The maintainer approved both changes to `CONTRACT/direct-agents.md` below. Keep the existing enforcement and add the new
regression tests.

#### R-ATSYP

Current summary and detail

> Prompts typed while the agent is starting or working queue locally and are sent in order once it is ready or the turn
> ends, except that an agent that takes a prompt mid-turn (its harness part says which) gets each one typed while it
> works at once, in order, ending its open turn there (exception in detail); `Esc` in an empty editor drops the last
> queued prompt or cancels the running turn.
>
> While the agent starts, every prompt waits in the desktop app, whatever its harness part says about mid-turn prompts,
> and the waiting prompts go in order once it is ready, or, to an agent that takes prompts only between turns, once the
> turn a launch prompt started there ends. `Esc` with an empty editor drops the last queued prompt, or cancels the
> running turn when nothing is queued. Which agents take a prompt mid-turn, and when such a prompt still waits, is their
> harness part's to say (Antigravity (ACP): R-7SXR6). A prompt sent at once has left the editor's queue, so `Esc` cannot
> take it back.

Approved summary and detail

> Prompts typed while the agent is starting or working queue locally and are sent in order once it is ready or the turn
> ends, except that an agent that takes a prompt mid-turn (its harness part says which) gets each one typed while it
> works at once, in order, ending its open turn there (exception in detail); `Esc` in an empty editor drops the last
> queued prompt or cancels the running turn. The built-in `/clear` discards waiting prompts as described in R-QHC43.
>
> While the agent starts, every prompt waits in the desktop app, whatever its harness part says about mid-turn prompts,
> and the waiting prompts go in order once it is ready, or, to an agent that takes prompts only between turns, once the
> turn a launch prompt started there ends. `Esc` with an empty editor drops the last queued prompt, or cancels the
> running turn when nothing is queued. Which agents take a prompt mid-turn, and when such a prompt still waits, is their
> harness part's to say (Antigravity (ACP): R-7SXR6). A prompt sent at once has left the editor's queue, so `Esc` cannot
> take it back. Each built-in `/clear` discards only prompts still waiting when each side handles it (R-QHC43). It never
> recalls one already taken for delivery. Later prompts follow whichever conversation it leaves. If a send predating the
> command appears neither sent nor held on reattach, the app names it as uncertain without putting it back in the
> editor.

#### R-QHC43

Current summary and detail

> Typing / at the start of a single-line prompt opens a non-focusing command menu above the editor (and above any
> pending ask bar) with built-in commands (/clear, /model, /effort) and any commands the agent advertises, navigable by
> Up/Down, Tab, Enter and Esc (Esc closes the menu without clearing the draft or cancelling a turn); the status line
> shows the active model and effort alongside the mode when advertised (command behavior in detail).
>
> `/clear` while idle starts a fresh conversation on the running agent (clearing the transcript and updating the
> conversation Restart resumes when the agent supports continuing), `/model` and `/effort` change the session's
> advertised configuration options, and an unrecognized `/command` submitted with `Enter` is forwarded as a normal
> prompt. A `/model` or `/effort` choice lasts for the agent's run and survives `/clear`; Restart starts again from the
> launch's model and effort, and Restart with opens on those launch settings.

Approved summary and detail

> Typing / at the start of a single-line prompt opens a non-focusing command menu above the editor (and above any
> pending ask bar) with built-in commands (/clear, /model, /effort) and any commands the agent advertises, navigable by
> Up/Down, Tab, Enter and Esc (Esc closes the menu without clearing the draft or cancelling a turn); the status line
> shows the active model and effort alongside the mode when advertised (command behavior in detail). Farhelm's `/clear`
> discards waiting prompts without confirmation, in the app when sent and on the host when processed, even if a fresh
> conversation is refused or fails. It starts a fresh conversation only when idle and ready (limits and recovery in
> detail).
>
> If the app cannot send Farhelm's `/clear`, the draft and queues stay as they were. When the app sends it, it discards
> the prompts still queued there. When the host processes it on a ready agent, it discards the prompts still waiting
> there. The menu warns about discarded prompts. Each side reports how many prompts and attachment references it
> discarded. Counts survive an immediate conversation switch within the same run of the supervisor. Uploaded files stay
> on the host and chips still in the editor stay there. A prompt already taken for delivery cannot be recalled. If a
> reconnect leaves a prompt sent before the command unaccounted for, the app names it as uncertain and leaves it out of
> the editor. A turn, a pending question, an unanswered setting change or a clear already in progress prevents starting
> another conversation. The discard still stands. The command neither cancels work nor answers a question. Otherwise it
> asks the running agent for a fresh conversation. Only once the agent names a valid new conversation does Farhelm clear
> the transcript and update the conversation Restart resumes when the agent supports continuing. A failed opening leaves
> the discard in effect. Later prompts follow the conversation the command leaves, subject to the ordinary delivery and
> failure rules and any later `/clear`. The two discards can happen separately. A disconnect or refusal before the host
> processes the command can leave its queue in place. Recovery from a checkpoint taken before the host saved the discard
> can bring those prompts back. Farhelm never retries the command on a guess. `/model` and `/effort` change the
> session's advertised configuration options, and an unrecognized `/command` submitted with `Enter` is forwarded as a
> normal prompt. A `/model` or `/effort` choice lasts for the agent's run and survives `/clear`; Restart starts again
> from the launch's model and effort, and Restart with opens on those launch settings.

### Editorial and module edits in the same PR

Apply these clause replacements. Keep the remainder of each rule and record the changes in the corresponding history.

#### `CONTRACT/direct-agents.md`

**R-0STE1 detail (editorial only)**

Current

> A `/clear` opens a fresh conversation, so the cue shows again until that conversation's first prompt or turn.

Required

> When `/clear` opens a fresh conversation, the cue shows again until that conversation's first prompt or turn.

**R-0STE1 detail (editorial only)**

Current

> A `/clear` opens a fresh conversation (R-BWGME), and one that fails the run (R-3CZP5) reads as failed in the same
> words,

Required

> A `/clear` that opens a fresh conversation (R-BWGME) but fails the run during setup (R-3CZP5) reads as failed in the
> same words,

#### `crates/farhelm-proto/src/direct_agent/CONTRACT.md`

**R-119V8 summary**

Current

> asks for a fresh conversation on the running agent

Required

> A viewer's `new_conversation` input asks the driver to discard held prompts on a ready run and, if possible, open a
> fresh conversation (R-BWGME). It carries nothing and names no way of starting a conversation.

**R-6A50T summary**

Current

> held prompts appear in it until sent

Required

> held prompts appear in it until sent or discarded (reattach on discard in detail)

**R-6A50T detail**

Current

> until then a held prompt is visible only in a snapshot's held prompts.

Required

> a held prompt is visible only in a snapshot's held prompts and leaves without a `UserPrompt` if discarded.

**R-6A50T detail**

Current

> the prompts the supervisor accepted and holds until the agent is free

Required

> the prompts the supervisor still holds

**R-6A50T detail**

Current

> and calls it unsent only when it is in neither (R-PXT0D).

Required

> and calls it unsent only when it is in neither (R-PXT0D). If a clear followed that send and neither shows it, its fate
> stays uncertain (R-A70GF). A discard refreshes the snapshot without a delivery event.

**R-119V8 detail**

Current

> and refuses it as it refuses any input it cannot act on (R-HCKBW) when it cannot.

Required

> and refuses the input only if it does neither (R-HCKBW).

**R-119V8 detail**

Current

> the viewer asks for the running agent to drop its conversation and start a new one.

Required

> the viewer asks to discard the prompts still held and open a fresh conversation on the running agent.

**R-MG4R6 detail**

Current

> and ask for a fresh conversation on the running agent (R-119V8)

Required

> and discard waiting prompts and ask for a fresh conversation on the running agent (R-119V8)

#### `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

**R-BWGME summary**

Current

> A viewer's conversation clear (`/clear`) opens a fresh conversation in the running agent only while it is idle and
> ready, else it is refused; the initial prompt is not sent again, the transcript and viewers reset only once the agent
> names a new conversation, a prompt sent meanwhile waits for the conversation the clear leaves, and a permission
> request meanwhile, or from another conversation, is cancelled (detail).

Required

> A viewer's `/clear` on a ready run discards prompts still queued at the agent, even if a new conversation is refused
> or fails. Only an idle, ready run opens a fresh conversation, never resending the initial prompt. The transcript
> resets only once the agent names a new conversation. Viewers refresh then and on a nonempty discard, which is reported
> with counts. Later prompts wait for the conversation the clear leaves. Permission requests meanwhile or from another
> conversation are cancelled (detail).

**R-BWGME detail**

Current

> A conversation clear is the viewer's `NewConversation` input (`crates/farhelm-proto/src/direct_agent`). It is refused,
> with nothing sent and a warning to that viewer (R-HCKBW), while a turn runs, a permission request is pending, prompts
> are queued, a mode or setting change is unanswered, another clear is under way, or the protocol session is not open
> (still starting, or failed). Otherwise

Required

> A conversation clear is the viewer's `NewConversation` input (`crates/farhelm-proto/src/direct_agent`). On a ready
> run, including a clear in progress, each such input reaching the driver first discards all prompts still queued there,
> including prompts from other agents. A nonempty discard is an accepted queue change that requests a checkpoint at
> once. Report counts of discarded prompts and attachment references. A successful fresh transcript carries no old
> conversation text. The runtime sends nothing to the agent while a turn runs, a permission request is pending, a mode
> or setting change is unanswered, another clear is under way, or the session is not ready. In those cases, warn that
> the conversation remains and explain why. With nothing discarded this is an ordinary refusal (R-HCKBW). When the
> session is not ready, the input is always refused before discarding anything. When no such condition holds,

**R-BWGME detail**

Current

> a warning says the conversation was not cleared, and everything stays as it was: the conversation, its transcript and
> viewers, its settings and the captured conversation.

Required

> a warning says the conversation was not cleared. Its transcript, settings and captured conversation remain, apart from
> notices. No discarded prompt is restored and there is no further viewer replacement for the failed attempt.

**R-ZE9PQ summary**

Current

> a viewer whose transcript is replaced (detail) is detached to attach again

Required

> a viewer whose transcript is replaced or whose supervisor discards queued prompts for `/clear` is detached to attach
> again (detail)

**R-ZE9PQ detail**

Current

> or whose transcript a `session/load` replay or a conversation clear (R-BWGME) replaces,

Required

> whose transcript a `session/load` replay or a conversation clear (R-BWGME) replaces, or whose supervisor discards a
> nonempty queue for that clear,

**R-D4659 summary**

Current

> otherwise queued behind a running one

Required

> otherwise queued behind a running one unless discarded by `/clear`

**R-D4659 detail**

Current

> sent in order as the agent becomes able to take each.

Required

> sent in order as the agent becomes able to take each unless discarded by a subsequent clear (R-BWGME).

**R-S4ME6 summary**

Current

> after a cancel was sent (detail).

Required

> after a cancel was sent. A clear can discard a prompt still held (detail).

**R-S4ME6 detail**

Current

> The runtime does not reorder or take back a prompt it has taken (R-PXT0D).

Required

> A later clear can discard any of these prompts while still queued (R-BWGME). The runtime never reorders or takes back
> a prompt already taken for delivery to the agent (R-PXT0D).

**R-650Q4 summary**

Current

> A prompt, permission answer, cancel or conversation clear is checkpointed with its input position before it is sent; a
> new runtime sends again only what the host never accepted.

Required

> A prompt, permission answer, cancel or conversation clear is checkpointed with its input position before it is sent; a
> new runtime sends again only what the host never accepted. Uncheckpointed actions, including a queue discard, can be
> lost (detail). A discard alone requests an immediate checkpoint and warns on possible loss during live core
> replacement (detail).

**R-650Q4 detail**

Current

> each such one is a warning to send it again if the agent did not act on it.

Required

> each lost message or queued prompt gets a warning. A queue discard can also be undone before the checkpoint is
> accepted. A warning about a lost clear must not advise repeating it without checking what is now queued. On
> replacement of a live core whose discard may be unsaved, warn that waiting prompts may still go and to check before
> clearing again. This covers a discard with no outgoing message. After process restart only the accepted checkpoint and
> journal remain. Never repeat a discard on replay.

**R-BWGME detail**

Current

> unless the clear fails the run

Required

> unless another clear discards it or the run fails

**R-S4ME6 detail**

Current

> Nothing goes mid-turn while a permission request is pending

Required

> Delivery of held prompts below excludes any discarded by a later clear (R-BWGME). Nothing goes mid-turn while a
> permission request is pending

**R-BWGME detail**

Current

> the transcript starts empty with no earlier events marked omitted

Required

> the transcript starts with no old conversation events or omission marker, retaining only discard counts from this
> opening in this runtime (including a further discard during opening)

#### `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

**R-05KGH summary**

Current

> a transcript replay or a conversation clear replaces the channel.

Required

> a transcript replay, a conversation clear or its discard of a nonempty supervisor queue replaces the channel.

**R-05KGH detail**

Current

> Until that answer, and when the clear does not happen, viewers keep their receivers.

Required

> Discarding a nonempty queue replaces the channel too, even if the conversation stays. Held rows are snapshot state. A
> discarded prompt will never have a delivery event to remove its row. Otherwise viewers keep their receivers until that
> answer and on a refusal.

**R-4TAK1 detail**

Current

> No final checkpoint is needed: every message the runtime sends is in an accepted checkpoint before its bytes go out
> (R-650Q4), and the next runtime rebuilds the same state by replaying the output after the stored checkpoint, so a
> final checkpoint would only shorten that replay.

Required

> Every message the runtime sends is in an accepted checkpoint before its bytes go out (R-650Q4). The next runtime
> replays output after the stored checkpoint. An input change missing from that checkpoint, including a queue discard,
> can be lost.

#### `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

**R-A70GF summary**

If the attachment-limit fix already clarified what happens beside an existing draft, keep that clarification and add
only the exception for `/clear` below.

Current

> handed back in the editor when that shows it neither sent nor held

Required

> handed back in an empty editor or named in a note beside a draft when that shows it neither sent nor held, except that
> a send outstanding at `/clear` dispatch is always named as uncertain in that case

**R-A70GF detail**

Current

> until its `UserPrompt` comes, or until the agent ends, fails or loses its session

Required

> until its `UserPrompt` comes, until a clear discards it (R-BWGME), or until the agent ends, fails or loses its session

**R-A70GF detail**

Current

> and the user decides whether to send it again.

Required

> and the user decides whether to send it again. An outstanding send predating a dispatched `/clear` could itself have
> been discarded. When neither sent nor held in the snapshot, name it in the uncertainty note even for an empty editor
> and leave the draft alone.

**R-F20D9 detail**

Current

> until it goes, and one on its way shows `sending…` until it comes back

Required

> until it goes or is discarded, and one on its way shows `sending…` until its echo or a new snapshot settles it
> (R-A70GF). Report discard counts separately from warnings about uploads and uncertain sends. A local discard proves no
> host action

**R-P8XKC detail**

Current

> while the slash-command menu is open it runs the highlighted command or choice (R-QHC43)

Required

> while the slash-command menu is open it runs the highlighted command or choice (R-QHC43) or follows R-51AQN when the
> pick is hidden or nothing is highlighted

**R-F20D9 summary**

Current

> a prompt waiting to go shows as queued and one on its way as `sending…`

Required

> waiting prompts show as queued until sent or discarded, one on its way shows as `sending…` until settled, and discard
> counts stay distinct from delivery and upload warnings

#### `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

**R-89Q4W detail**

Current

> they go first, and each leaves the held list when its `UserPrompt` comes.

Required

> they go first, and each leaves the held list when its `UserPrompt` comes, unless a clear discards it and a fresh
> snapshot replaces the list (R-BWGME). Dispatch alone never releases the gate.

**R-51AQN summary**

Current

> Built-ins never queue, and `/clear` keeps the chips (rest in detail).

Required

> Built-ins never queue. Dispatching `/clear` discards locally queued prompts with a visible note and keeps the editor's
> chips (withdrawn or hidden agent choice and feedback in detail).

**R-51AQN detail**

Current

> the supervisor refuses a `/clear` mid-turn (R-BWGME).

Required

> the supervisor refuses to open a new conversation mid-turn but still discards prompts it holds (R-BWGME). Dispatch
> discards the local queue before a turn ending can flush it. The menu names that loss and a note counts local discards
> including attachments, warns of discard on receipt at the agent, and stays visible across stream refreshes separately
> from upload and uncertain-send notices.

**R-51AQN detail**

Current

> and Enter reads the typed text as with the menu closed.

Required

> and Enter reads the typed text as with the menu closed. Exception for a picked agent `/clear` that is withdrawn or
> hidden. Never fall back to the built-in while that pick stands. Refuse the stale choice until the user edits, chooses
> another row or dismisses the menu.

**R-51AQN detail**

Current

> Enter, Tab and the arrows then treat it as closed, and Escape closes it as it would a drawn menu.

Required

> Enter, Tab and the arrows then treat it as closed, except that Enter never substitutes the built-in for a hidden agent
> `/clear` pick. Escape closes it as it would a drawn menu.

### Concerns

- R-3BX7G and older/newer peers. Yes. The same input would now destroy pending work. Use the next helm–supervisor
  protocol version and update its pin, keeping its fieldless encoding and greeting refusal. No compatibility fallback,
  cross-version decoding or changed message fixture. See `crates/farhelm-proto/CONTRACT.md`, its grid, launch and
  direct-agent contracts, the shared agent-relay and agent-credentials contracts and
  `CONTRACT/durability-and-upgrades.md`. No change to launch, grid, relay or credentials.
- R-6D400. No change to host protocol, adoption, saved field meaning or replay. A format-2 clear in progress already
  holds **later** prompts. Restoring that state must never reapply a discard. Keep the v1 and v2 blobs unchanged.
- R-ZM4W8 and restart. No new format, retention policy, stored interpretation or default. The user removes work. An
  accepted checkpoint after the discard must reflect that removal, as with any queue mutation (supervisor direct-agent
  CONTRACT and INTERNALS). There is no new recovery of desktop state.
- R-QMPWJ. No removed path or stricter input on resumed or older sessions. Keep the legacy mid-turn default and restored
  queues unless a new clear reaches them.
- R-RDJKN and R-C5698. No feedback endpoint, update fetch, installer, bundle, published files or upgrade layout change.
- No agent CLI or terminal behavior changes. No additional connection, credentials, trust or per-harness or per-provider
  branch.
- Destructive action, yes. Discarding queued prompts can lose work even on failure. The maintainer accepted the loss and
  the gap between dispatch and receipt. Preserve editor chips, uploaded files and active processes. See
  `CONTRACT/durability-and-upgrades.md`, `CONTRACT/destructive-consent.md`, `CONTRACT/attachments.md` and
  `CONTRACT/direct-agents.md`. No session lifecycle or process confirmation changes.

The existing note collision in R-1S9PD is separate. Do not let any new discard notice hide upload failures or uncertain
sends. If another change has already corrected the older collision, preserve that fix. No change to the attachment limit
or upload policy belongs here.

### Review at execution

Run the independent spec-compliance review in `.agents/spec-compliance-review.md` before pushing any PR that edits specs
and on the entire stack before delivery, per `plans/.agents/executing.md`, “Executing one plan”, steps 8 and 11. Resolve
every fix, rerun incomplete reviews and block under step 10 for any rule change needing the maintainer that the approved
wording here or a later decision does not cover.

## Release note

No release note needed.
