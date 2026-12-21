# Make a direct agent turn easy to follow

Status: open

When I return to a session, I want to see what the agent is doing, who needs me and how long I've been waiting. Start
with Antigravity (ACP). Once the basic experience works there, add direct Codex support to the same surface. Keep the
existing terminal modes available. Claude Code informs design decisions only. A direct Claude Code integration and child
conversation history are out of scope.

Use [the animated turn](https://snippets.scode.org/s/agent-turn/) as the visual target for the direct-agent pane. The
decisions here take precedence over the demo. Keep pinned children deferred on Antigravity and omit child history. The
recording, example agents and timings are illustrative.

## Visual redesign before Codex

**Resumed 2026-12-21.** In real use, two short exchanges were dominated by turn labels, a protocol notice, the dictation
instructions and three copies of a long audio path. The transcript and timing plans delivered the interactions. Their
tests didn't establish whether the conversation looked like the proposal.

Plan all three pieces in one sitting. The layout establishes the visual target. The voice work needs information that
today's prompts don't retain, while reply formatting can proceed without it. Give each its own plan and make both
follow-ups depend on the layout with `(after …)`. Carry the visual target and comparison below into each goal. The
maintainer wants the whole phase to run without intermediate visual sign-off. Don't hold a plan for a layout review.
Have the reviewers compare the rendered result with the mock and correct discrepancies as the work lands.

### Conversation and activity

- Match the mock's terminal pane, excluding the replay controls. Give each prompt a subtle full-width tint, a strong
  leading mark and breathing room. Let the reply stand out. Separate exchanges more than adjacent lines within one. Keep
  the monospace grid. Make secondary text quieter through weight, size and spacing while keeping it legible.
- Give current work a distinct one-line header, with plan progress and elapsed time. Keep reply ages and durations
  visually aligned with what they measure. Keep the frozen duration on a quiet completion row. Drop redundant turn
  dividers and the repeated “turn N done” header. Keep cancellations, refusals, limits and recovery states unmistakable.
- A folded thought or tool gets one visual line even with a long title. Make disclosure obvious. Nest expanded output
  under the action with an indented rule. Use restrained color for changed lines and a clear failure marker. Keep failed
  and unknown command outcomes open. Preserve access to the full retained details, manual folds and scrollback.
- Retain the quiet experimental notice (R-X7A0R). Handle the documented session information update quietly at its source
  so new turns don't show `unhandled session_info_update`. Preserve notices for genuinely unknown updates (R-GB1W8),
  older history, actionable errors and lost-output warnings.
- Separate the composer and its hints from the conversation with thin rules. Check the transition from idle through
  listening and upload, including the meter, timer and input picker. Keep the exact approval and draft usable together.
  Preserve the existing approval safeguards and dictation send policy.

### Sent voice prompts

- Show a sent recording as one expandable prompt, e.g. `Voice prompt · voice-1.wav · 0:06` when duration is known. Put
  the generated instruction and full attachment path inside. Keep the user's own text visible. Fold only what Farhelm
  knows it generated. Never guess from a filename or matching prose. Leave the editable draft and the prompt sent to the
  harness intact.
- Plan for the origin of the generated instruction and the recording duration to survive queueing, retraction, recall,
  reattachment and supervisor restart. Today's prompt records contain only text and attachment paths. Check protocol and
  checkpoint compatibility. Show edited instructions and anything of uncertain origin in full, including older or
  replayed prompts without that information.

### Formatted replies and paths

- In the attachment row, tool title and reply, shorten long paths in the middle to keep the filename visible. Preserve
  the full text on expansion. Don't infer that a relative path and a file URI refer to the same file.
- Show Markdown quotes, emphasis, code and links readably, including the agent's quoted interpretation of a recording. A
  compact label can disclose the full target. It can't open a hidden destination. Keep `file://` links inert. Preserve
  existing checks on fully displayed web addresses and file paths, escaping and copy of visible text (R-Z6HX9). Keep
  approval details exact throughout.

### How to judge the result

At planning, save fixed reference frames from Prompt, Thinking, Approval, Voice + approval, Failure, Edit and Reply. Use
the following expected differences. Antigravity leaves commands without confirmed exit status open with the existing
preview, shows only available edit details and has no pinned children. Identify any required changes to the transcript
defaults and startup rules (R-F20D9, R-0STE1) before execution.

Start the layout plan with reproducible scenes in the real desktop renderer using synthetic data. Capture the current
pane before changing it. Reuse the scenes across plans and for future visual regression checks.

1. Recreate the reported case. A typed “Testing, testing.” gets a short reply after a long thought and two reads. A
   voice prompt follows, then a read of a deeply nested WAV and a reply containing a Markdown file link and quote.
   Include the routine session update. At a glance the reader should find both prompts and answers. Expand the audio row
   and verify that the original instruction and path are still available.
2. Recreate the mock's busy turn with supported events. Capture thinking, overlapping tools, grouped reads, an approval
   with a draft and recording, a failed command, an edit and the final reply. Check the transition back to idle, a
   reconnect and the aged reply. Look for jumps, clipping and controls obscuring the conversation.

Each plan must show the affected scenes before and after alongside the reference frames at comparable pane widths.
Include a normal window and the 720×560 minimum. Inspect the rendered result for hierarchy, contrast, spacing and
density. Exercise transitions in the app with a simulated agent. Stage recording states for screenshots and reserve real
microphone checks for macOS. Record the comparison, where to see the images and deliberate differences in the report. A
passing layout test or an updated screenshot baseline alone cannot establish visual fidelity.

Once all three pieces land, show the combined result to the maintainer for tweaks before planning direct Codex. Check
the remaining live behavior with opt-in as described below.

## What the turn should feel like

- Keep the flat terminal layout, local editor and streaming replies. Show the current operation in one line. Prefer a
  concrete action over an older progress report. Only say “Thinking” when reported. Fall back to “Working” when that is
  all we know. Show plan progress when supplied.
- Group consecutive reads and searches. Show live command output, fold successful commands to a result, keep failures
  open and show small diffs inline. Keep the command, paths and available details accessible. Respect manual folds,
  selection, copying and scrolling back through output. The maintainer chose to fold successful commands by default.
  Update R-F20D9, which keeps them open today, with the change. If the harness confirms only that the tool finished and
  leaves the command's outcome unknown, keep it open.
- Show reply age by default, with exact local time on hover. Distinguish that from elapsed turn, operation, subagent and
  approval wait times. Freeze durations on completion. Include waits in turn time and count parallel work once. Preserve
  timestamps across reattachment. Omit unavailable times. Never date replayed history by when it was loaded.
- Pin active subagents above the prompt. Give each a stable row with the assignment, latest known action, state and
  elapsed time where available. If space runs out, prioritize agents needing attention and offer the rest through a
  count. Keep confirmed background work visible after a parent reply. Leave a compact record at the delegation point
  only if the harness reliably links the two. With just a child ID and root, use a stable neutral label and record
  completion where reported. Never match by timing or order. No child transcript collection, polling, replay or
  drill-down.
- Keep the exact approval request and the draft visible together. Attribute a request only when its source is known.
  Keep voice controls above the editor without hiding approvals or pinned work. Coordinate with the separate voice
  dictation work, which owns when dictated text goes into a draft for review and when it can be sent automatically.

## Constraints for every plan

Apply R-K9N6P in INTERNALS.md. Cite the provider's documented contract for each dependency in the plan. Recheck the
versions and modes being targeted. Leave a feature out if it requires guessing. No Farhelm-generated summaries,
including calls to another model. Show progress or reasoning summaries supplied by the harness. Formatting a reported
action, counting reads and displaying elapsed time are fine.

Every plan, including work specific to one harness, must say what changes, if anything, when applied to
[Codex app-server](https://developers.openai.com/codex/app-server/) and the
[Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript). For example, a Codex thread can outlive a
delegation call and a Claude task can report progress without a new assistant message. A harness might provide a stable
child identity without a role, or tool activity without a summary. Keep capability decisions in the harness integration
(R-48XTJ). Let shared UI consume the capabilities and the events actually supplied for this session. Support richer
features independently. Missing detail must neither disable unrelated features nor produce fake progress. After a gap,
distinguish unknown state from idle, success and failure.

## Evidence and open questions

In isolated trials with Antigravity CLI 1.6.1, the parent sent thought chunks and tools. The delegation tool finished in
about a tenth of a second while the child worked for roughly another twenty seconds. Even advertising the
[ACP subagents capability](https://agentclientprotocol.com/protocol/v1/subagents) yielded no child announcements. That
capability is optional. Never equate a successful spawn with a finished child, or use a parent reply to infer that
children stopped.

[Antigravity ACP hooks](https://antigravity.google/docs/ide/extensions/acp/) and the
[hook field reference](https://antigravity.google/docs/hooks/) are promising. A workspace hook saw separate conversation
IDs, a common root, child tool activity and a child Stop. The parent reported Stop with fullyIdle false. The apparent
link from the spawn result to the child ID was inside free text. Do not parse it. Can we identify children reliably
without pairing them to a specific assignment? Can we distinguish concurrent and nested work, reused children, stale
events after restart, and requests needing user input? Which facts survive reconnect? Keep optional activity reports
separate from authority to approve or control a session.

Check that any hook documentation applies to the CLI running in ACP mode. R-C30Z4 rules out persistent hooks, workspace
trust setup and a Settings switch. Keep the checkout untouched (R-GQKEJ). Only a protocol permission request puts the
session in Waiting (R-CGZ9J). Raise any proposed exception with the maintainer before planning it.

## How far to plan

The first Antigravity round below has landed. The visual redesign above is next. The later review decisions supersede
the original sequence where they differ.

Start the first planning round with an audit of the existing Antigravity adapter against R-K9N6P. In particular, the
adapter cites observations or assumptions for mid-turn prompts (R-7SXR6), Guarded mode IDs and how to detect a
permission bypass. Check resume, configuration and instruction delivery too. Record evidence and gaps here. Bring
unsupported behavior to the maintainer before changing it. Don't build new work on those assumptions.

In the same sitting, plan the transcript and timing changes separately. Make work that depends on an audit finding wait
for its resolution, or leave that dependency out. Order the plans if they share rows or replay changes. Include the
approval and draft layout in the transcript work.

Voice layout changes must wait until voice dictation lands. If the dictation plan is still queued, put
`(after voice-dictated-prompts.md)` on the queue entry for any plan that changes the voice layout. Split that work out
if the rest of the transcript can land independently.

The subagent investigation can proceed independently. Both investigations deliver documented findings and open questions
in this brief for maintainer review. Neither authorizes changes to the adapter or hook setup.

Next, plan pinned rows for what the investigation establishes. If there's no documented way to identify active children,
keep the delegation call visible as a tool and bring the gap to the maintainer. Bring any new installation or
configuration requirement to the maintainer too.

With opt-in for live trials, reassess on a real Antigravity turn with parallel work, a failed command, an approval and a
reconnect. Check that a reader can tell what is current and what needs attention even when optional signals are missing.
Resolve material gaps with the maintainer before calling the experience ready. Then plan direct Codex launch,
interaction and recovery against the documented app-server interface, followed by the richer activity it can supply.
Revisit the split once the shared surface exists. Do not require Antigravity to match Codex.

## Interface audit findings

**Keep command results expanded.** A successful tool call leaves the command's exit status unknown. Sending another
prompt while Antigravity is working steers the same turn according to Google. Farhelm ends one turn and starts another.
Don't use that boundary to measure how long the agent worked.

This audit covers local `agy acp` in Guarded and YOLO over ACP v1, targeting Antigravity CLI 1.6.1 and checking the
assumptions behind the 1.5.28 adapter observation and the 1.5.30 notes in TODO.md.
[Google's ACP guide](https://antigravity.google/docs/ide/extensions/acp/) covers third-party clients. It's a rolling
reference. The [release history](https://antigravity.google/docs/changelog/) snapshots available during review differed
on whether they included 1.6.1. The findings describe the published interface. Coverage of individual builds across
Farhelm's two-week support window remains unverified (R-J5SR4). Trials can't establish support (R-K9N6P).

The implementation references below are to the supervisor's `direct_agent/antigravity.rs` and `direct_agent/acp.rs`
unless otherwise stated. The rules describe what Farhelm intends. The findings leave them and the running adapter
unchanged.

### What the transcript can show

[ACP v1 tool calls](https://agentclientprotocol.com/protocol/v1/tool-calls) identify a call by `toolCallId`. A
`tool_call_update` can change individual fields. Supplied `content` replaces the array. Google describes commands, paths
and streamed edits. Neither reference promises a complete command line or a live stdout stream for every call.

- `start_tool` reads the title, `locations` (path and line) and bounded text and diff content (path, old and new text).
  `tool_kind` recognizes read, edit, delete, move, search, execute, think and fetch. Anything else becomes Other.
  `update_tool` drops updates for forgotten calls, ignores kind changes and sends only the outcome and optional body
  with a finishing update. A missing detail can also mean Farhelm dropped it.
- `completed` and `failed` report tool success and failure. Other statuses leave a new call open. `execute` includes
  running code. Neither Google nor ACP v1 says a completed execution implies exit zero or specifies a reliable exit
  field here. `rawOutput` is arbitrary JSON and the driver doesn't read it.
  [ACP client terminals](https://agentclientprotocol.com/protocol/v1/terminals) have a nullable `exitCode`, but Farhelm
  disables that capability. For `antigravity-acp-turn-transcript`, keep even completed commands expanded by default
  (R-F20D9). Never infer success from the title or output.
- [Content blocks](https://agentclientprotocol.com/protocol/v1/content) support text and resource links. A file URI
  doesn't establish access. Farhelm shows assistant and thought text as it arrives, and treats each replayed user text
  chunk as a prompt during load. It ignores message IDs. A chunk needn't be a whole message. Replay arrival gives no
  original timestamp.
- Farhelm replaces its bounded [plan](https://agentclientprotocol.com/protocol/v1/agent-plan) checklist on update, keeps
  content and status, ignores priority and treats unknown states as pending. It takes names and descriptions from
  [command updates](https://agentclientprotocol.com/protocol/v1/slash-commands) and sends agent commands as ordinary
  prompts. Its own `/clear` is separate. It ignores usage updates, limits notices for unknown updates and stray output
  and refuses unknown requests (R-GB1W8). Silence gives no evidence of idle time.

### Steering and cancellation

**Turn boundary contradicted.** Google's [Work with the agent](https://antigravity.google/docs/ide/extensions/acp/)
describes same-turn steering. [ACP v1 turns](https://agentclientprotocol.com/protocol/v1/prompt-turn) describe another
prompt after the response. Neither explains which overlapping reply ends the work, in what order replies arrive, or
whether background commands survive steering.
[ACP v2's preview](https://agentclientprotocol.com/protocol/v2/prompt-lifecycle) separates prompt insertion from
foreground state. Farhelm speaks v1.

`takes_prompt_mid_turn` always returns true. Once ready, Farhelm sends immediately unless it knows of a pending
permission request or has sent a cancel on the turn. It synthesizes `end_turn`, ignores the earlier prompt's eventual
reply and carries running calls into a new turn (R-ATSYP, R-7SXR6, R-S4ME6). That can hide a stop or error. Even for a
single prompt, Farhelm assumes normal completion if the required `stopReason` is missing or unknown. Only `end_turn`
explicitly reports that. It recognizes token and request limits, refusal and cancellation separately.

ACP uses `session/cancel`, cancelled answers to outstanding permission requests and a cancelled prompt response. Updates
can still arrive in between. Google says cancellation ends open calls and abandons permission requests. Farhelm also
marks unfinished calls Cancelled locally at ordinary turn end and when clearing replayed calls after load. Neither a
local label nor a closed tool call establishes that every background process exited.

### Launch and permissions

**Documented launch.** The helm's `launches.rs` uses Google's `agy acp` over standard input and output. YOLO adds
`--dangerously-skip-permissions` for automatic tool approval. Google's
[CLI permission rules](https://antigravity.google/docs/permissions/) give explicit deny and ask rules priority even over
that preset. Google limits its recommendation to sandboxed or disposable environments. The supervisor skips the initial
mode switch for YOLO. Offering just Guarded and YOLO, defaulting to Guarded without a flag and borrowing the terminal
agent's model catalog are Farhelm choices in `farhelm-proto/src/launch.rs` (R-GXK7M, R-X38P6).

**Documented Guarded IDs.** Farhelm prefers `auto`, which can approve edits and safe commands and asks before
irreversible actions. Availability depends on account and OS sandbox support. The fallback `default` asks about edits
and commands subject to [permission settings](https://antigravity.google/docs/permissions/). Guarded doesn't promise a
question for every action.

**Optional mode reports.** The deprecated [session modes](https://agentclientprotocol.com/protocol/v1/session-modes)
interface supports `session/set_mode` and `current_mode_update`. The
[v1 schema](https://agentclientprotocol.com/protocol/v1/schema) allows missing or null `modes` on new, resume and load.
Google doesn't promise them on every opening. Unless already in a mode Farhelm accepts, a failed or unavailable switch
fails Guarded setup before a prompt, including on Restart and after a successful conversation switch with `/clear`
(R-3CZP5).

Google also exposes the `mode` config option.
[ACP recommends](https://agentclientprotocol.com/protocol/v1/session-config-options) clients supporting config options
use those exclusively. Agents should keep both interfaces in sync, but needn't. Farhelm treats the mode option and the
`switch_mode` tool as Other. Guarded and the observed YOLO flag can miss a change reported only through configuration.

**Unverified bypass detection.** Farhelm accepts IDs ignoring ASCII case, even an unlisted current ID, but excludes
listed modes whose ID or name contains `yolo`, `bypass`, `skip` or `dangerous` ignoring case. Google documents neither
matching rule nor a full bypass among its four listed modes. A label can wrongly prevent launch or misstate whether a
switch enabled YOLO. Opening alone never sets the observed YOLO flag. A switch classified as unrestricted sets it even
if its answer was lost. It survives switching back and clearing, but a supervisor restart can clear it without a listed
unrestricted current mode.

**Questions and approvals.** Only a pending `session/request_permission` puts the session in Waiting at the supervisor
(R-CGZ9J). Google describes [elicitation](https://agentclientprotocol.com/protocol/v1/elicitation) forms for questions.
Farhelm doesn't advertise that capability, so the agent asks in chat without triggering Waiting.

The [tool permission protocol](https://agentclientprotocol.com/protocol/v1/tool-calls) supplies a session ID, a tool
update and choices. Farhelm answers with the selected option ID or cancellation. The option name gives the scope. The
allow/reject and once/always kinds are presentation hints. Farhelm maps unknown kinds to AllowOnce. For a restored
request missing its action, it trusts rejection kinds as safe refusals and won't send an approval. Farhelm fixes the
displayed action and choices at arrival, filling omitted fields from the running call. It cancels unshowable, oversized,
wrong-session or replay requests and withdraws uncertain requests after output loss. Its reconnect and stale-answer
safeguards are local (R-N40W8, R-2G0T3).

### Opening and continuing conversations

**Unchecked negotiation.** [Initialization](https://agentclientprotocol.com/protocol/v1/initialization) requires
compatible versions. Farhelm identifies itself as `farhelm`, requests version 1, disables client file and terminal
operations, but doesn't check the returned version. Google documents reuse of CLI credentials. A client needing
interactive sign-in can fail here.

**Documented continuation.** [Session setup](https://agentclientprotocol.com/protocol/v1/session-setup) covers an
absolute working directory, an empty MCP server list and independent sessions on one connection. The initial prompt
follows setup over ACP. For a named start or Restart, Farhelm prefers `session/resume` without history
(`agentCapabilities.sessionCapabilities.resume`, an object). It accepts any non-null advertisement, even malformed
`false`. When unavailable or refused it tries `session/load` if `agentCapabilities.loadSession` is true. Load replays
updates before success. Failure to continue leaves the carried transcript, sends no initial prompt and never substitutes
a fresh chat (R-JE2Q9, R-A6JEC). Google supports CLI conversations and imports conversations from earlier ACP extension
releases under the same ID. Reopening App and IDE conversations fails with `-32002`.

**Local ID restrictions.** The v1 schema requires a unique string `sessionId` on new. Neither reopen response defines a
replacement ID. Farhelm keeps the requested ID by default but accepts a returned one, which could redirect later prompts
and capture. Neither reference guarantees Farhelm's ID restrictions.

- Opening needs a nonempty ID without controls, at most 128 bytes (`MAX_SENT_CONVERSATION_ID`). An overlong requested ID
  fails before sending it.
- Named starts and capture also require graphic ASCII without quotes or backslash, no leading dash, no reserved
  placeholder and no `pi:`, `omp:`, `codex:`, `grok:` or `claude:` prefix (supervisor `agent_kind/mod.rs`,
  `accepts_reported_conversation`, and `farhelm-proto/src/conversation.rs`). Farhelm reports an ID for capture only with
  a continuation capability. A usable live ID can thus fail capture for Restart.
- Farhelm's `/clear` discards held prompts on a ready run and asks for `session/new` only when idle and otherwise clear
  to switch. It requires a different, capture-compatible ID even without continuation. An invalid ID leaves the old
  conversation but doesn't restore discarded prompts. It never repeats the initial prompt (R-QHC43, R-BWGME).

### Settings and instructions

**Documented IDs, unreliable categories.** Google documents `model` and `thought_level` as option IDs. The account
determines the models and the model determines the available thinking levels. There's no guarantee the terminal catalog
matches. Farhelm identifies them by optional `category`, which
[v1 configuration options](https://agentclientprotocol.com/protocol/v1/session-config-options) reserve for presentation.
ACP explicitly forbids requiring categories for correctness. Farhelm relies on them to apply launch choices, so a
missing category can prevent setting the requested model or effort. Farhelm flattens groups recursively and ignores
option type. The documented select shapes are flat or grouped one level deep.

**Unconfirmed settings.** Farhelm matches launch choices by value ID then label ignoring ASCII case, and carried choices
by exact ID. It applies model before effort because the options can change. `session/set_config_option` takes a session
ID, config ID and offered value and returns the complete configuration. A `config_option_update` can replace it too.
Neither document promises request-order replies. Farhelm assumes that order. A select requires `currentValue`. Farhelm
can infer the first choice when omitted, fill in a requested value still offered on success or trust a bare
acknowledgment. That can show or save a wrong model or effort across Restart and `/clear`. ACP also defines ordered
initial `configOptions` on new, load and resume when `sessionCapabilities.options` is advertised. Google support for
that capability is unverified.

**Unverified instruction delivery.** Unless instructions are off, Farhelm sends `_meta.antigravity.systemPrompt.append`
on new (including clear), load and resume without negotiation (R-C30Z4).
[ACP extensibility](https://agentclientprotocol.com/protocol/v1/extensibility) allows custom metadata. That page gives
no blanket requirement to ignore unknown keys and Google's guide doesn't document this key. A successful opening doesn't
establish delivery. The standard session setup above defines a different, top-level `systemPrompt` with text blocks and
mode `append` when advertised through `sessionCapabilities.systemPrompt`. Google support is unverified. On reopen the
agent may retain earlier instructions when omitted or defer a change.

### Decisions for review

These are the audit's recommendations for the maintainer to consider before changing behavior.

- How should Guarded handle unknown modes? Read and set the documented `mode` option by exact ID and stop sending
  prompts when approval behavior is unknown, even if that limits mode switching.
- Should questions outside approvals get their own indicator? Consider elicitation separately and keep Waiting specific
  to permissions.
- Should prompts queue until the reply? Give up immediate steering until there's a documented way to track overlapping
  replies within one turn. Defer timing that depends on this boundary.
- When should opening fail? Reject incompatible negotiation and conflicting reopen IDs to avoid misdirecting prompts.
  Allow a usable new session with a visible warning if Restart can't recover it.
- Which settings should carry over? Use Google's IDs and leave incomplete answers unconfirmed even if that loses a
  selection.
- When can Farhelm send instructions? Require advertised standard append and otherwise omit them, with no hooks, trust
  setup or checkout changes.

### What transfers

Keep unknown outcomes visible and let each integration say what it can report (R-48XTJ).
[Codex app-server](https://learn.chatgpt.com/docs/app-server) steers the active turn with `turn/steer` and a matching
`expectedTurnId` and documents an optional `commandExecution.exitCode`. The
[Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) can combine queued inputs into one turn after
an interrupt and report elapsed seconds in `tool_progress` independently of assistant text. Progress alone says nothing
about exit status. Each provider needs its own evidence for permissions, identity, replay, settings, instructions, turn
boundaries and command results.

## Subagent event contract findings

The supported minimum is the delegation tool call when reported (R-F20D9), alongside the session's own turn and
permission state. A child can outlive the call and the parent's first reply. An open turn doesn't identify which
children are still busy. Hold off on pinned rows.

This review checked the rolling guides on 2026-12-20 against Antigravity CLI 1.6.1 (the trial version and latest entry
checked in the [CLI changelog](https://github.com/google-antigravity/antigravity-cli/blob/main/CHANGELOG.md)). The trial
establishes no contract (R-K9N6P). Google's [ACP guide](https://antigravity.google/docs/ide/extensions/acp/) documents
`agy acp` over ACP v1. Farhelm's Guarded prefers `auto` when available and falls back to `default`
(`direct_agent/antigravity.rs`). Auto allows edits and safe commands and asks about irreversible actions. CLI rules can
also allow or deny without asking. YOLO (`--dangerously-skip-permissions`) auto-approves tool permission requests unless
explicit CLI deny or ask rules apply (see "Launch and permissions" above). Neither mode promises a separate child event
stream or reliable hook delivery.

### What Google documents about background work

The [CLI release notes](https://github.com/google-antigravity/antigravity-cli/blob/main/CHANGELOG.md) describe behavior
relevant to the editor without specifying a child identity on the wire.

- 1.5.15 keeps the prompt turn open across wake-ups for non-daemon background work and subagents. Daemons needn't hold
  it open. This explains why the session can still show Running after a reply. Don't infer a child outcome from a turn
  boundary, particularly when another prompt interrupts it (R-7SXR6).
- 1.5.10 describes forwarding activity and permission requests after a turn and stopping background work and subagents
  on prompt cancellation or session close. Neither operation supplies a per-child receipt.
- 1.5.16 describes forwarding child approvals, forms and questions to the editor and routing answers back in `default`
  and `accept-edits`. Don't extrapolate to `auto` or YOLO. The note doesn't say which session ID arrives. A request
  relayed on the root alone can't identify the child. 1.6.0 mentions a 60-second permission timeout specifically for
  `self` and hidden `run_workflow` workers. Don't use that as a general ACP deadline.

### What a client can learn over ACP

[Initialization](https://agentclientprotocol.com/protocol/v1/initialization) selects a major version.
[Subagents](https://agentclientprotocol.com/protocol/v1/subagents) are optional even within v1. Farhelm's
`direct_agent/acp.rs` omits `clientCapabilities.subagents`, so the server must withhold child announcements. In the
separate trial the client sent `subagents: {}`. That lets the server expose children. It need never do so. There's no
corresponding server flag. The first `subagent_update` is the evidence, and even then some work can stay on the parent.
Google's [ACP server guide](https://antigravity.google/docs/cli/acp/) makes no commitment to expose children in either
mode.

For a server that exposes children, the protocol distinguishes ownership, assignments and activity.

- An announcement's `params.sessionId` names the immediate parent. Its `update.sessionId` identifies a child
  conversation that can take more work. This distinguishes siblings and preserves nesting. Tool updates can interleave
  across sessions. A call ID is local to its session. A tool's optional `session` reference can link the operation to a
  child, including a wait on an existing child. A role (`description`) or reference alone doesn't identify an
  assignment. A `session_message` can name the parent as `senderSessionId` and link both views via `senderMessageId` and
  `recipientMessageId`. Use only an explicit assignment link. Otherwise use a neutral label. Never match by timing,
  order or spawn text.
- The parent's update reports the child's foreground state when known. `running` can outlast a parent reply.
  `requires_action` says someone needs to act. `idle` allows reuse and needn't give a reason. `unknown` reports lost
  visibility. Attribute permission requests by their own session ID, including a parent's request to delegate. Keep the
  original request with its source even across reuse. A state change grants no authority to answer or cancel.
- On disconnect, drop any claim of current activity. Reconnect through the parent and discard old child state and
  capabilities. With `session/load`, only updates after the successful response can confirm current state. With
  `session/resume`, updates can be current even before the response, but discard them on failure. Restoration is
  provider-dependent. Missing evidence leaves the outcome unknown.

Advertising support would commit the client to handling child requests, session messages and method restrictions even
outside a parent turn. No child history is needed for this investigation.

### What the hooks add

The ACP guide lists only workspace `.agents/hooks.json` and global `~/.gemini/config/hooks.json`. The
[native hook reference](https://antigravity.google/docs/hooks/) explicitly includes custom ACP clients in the CLI's
discovery and execution model, including installed plugins. The
[CLI plugin guide](https://antigravity.google/docs/plugins/) lists `~/.gemini/config/plugins/`. The
[discovery guide](https://antigravity.google/docs/customization-discovery/) also lists workspace `.agents/plugins/`. The
ACP flag list gives no per-launch hook file. CLI settings aren't a hook location.

- A delivered event identifies a conversation by UUID. From CLI 1.5.22, `rootConversationId` equals `conversationId` at
  the root and identifies the top ancestor otherwise. Given a known root, distinct IDs can distinguish concurrent child
  conversations even without an assignment. They don't tell us the immediate parent of a nested child, whether the child
  is on its first assignment or which ACP session ID corresponds to the UUID.
- Native `SessionStart` describes a new conversation without promising every child start or identifying reuse.
  `PreToolUse` and `PostToolUse` can identify the reporting conversation's tool and arguments. One `invoke_subagent` can
  take multiple prompts. Its call ID identifies the call. The post-hook result is replaceable text, with no documented
  mapping from each prompt to a child UUID. Don't parse it. `send_message` doesn't specify a UUID format for
  `Recipient`. `manage_subagents` can take `ConversationIds` for management operations, but its arguments don't confirm
  delivery, reuse or termination.
- A child's `Stop` reports the end of an execution loop. A hook can even request continuation. On the parent,
  `fullyIdle: false` can mean a background command is still running. It doesn't identify a child. `true` covers the
  agent, background commands and asynchronous tasks. The reference doesn't say whether that includes subagents. No hook
  here identifies an outstanding approval. A tool about to run may never need one.
- A timed-out user hook can lose an event while execution continues. The reference gives no complete roster, replay
  guarantee or generation marker that would separate delayed reports from fresh work after a supervisor or app restart.
  `executionNum` counts execution attempts. It cannot establish freshness across reconnects.

Don't carry the native fields over to [portable plugin hooks](https://antigravity.google/docs/build-plugins/). Their
`session_id` names the root even for a child's tool. They omit child starts and limit Stop to normal top-level
completion.

### Why the existing capture hook can't supply the rows

Farhelm's opt-in Antigravity terminal integration installs a global plugin under `~/.gemini/config/plugins/farhelm/`
(`agent_kind/antigravity.rs` and `persistent_hooks.rs`). SessionStart and Stop call the stable forwarder without
`--announce`, credentials or a session ID in the files. Disabling setup leaves the files in place. A globally enabled
plugin can therefore run outside the intended session. Launch must work without it.

The reporter in `crates/farhelm/src/hook.rs` rejects marked children, but its Antigravity parser supplies no child
marker and ignores the root ID. It answers with `{}` even on failure. The supervisor's `hook_report.rs` keeps only the
latest Antigravity report per session. A same-process child can overwrite the parent's report before the terminal
integration checks the transcript and rejects the child. A single slot can't preserve concurrent activity or recover
missed events. Keep it separate. Direct sessions get their restart identity over the protocol and refuse hook capture
even if that plugin runs.

Farhelm currently ignores updates with a known different session ID and cancels such permission requests. Changing the
initialization flag alone would lose child activity. Only an outstanding protocol permission request puts the ACP
session in Waiting at the supervisor. The app separately shows blocked sessions as Waiting. Preserve the actual request
and choices. Treat activity as untrusted display data, never as permission to act. Farhelm's own reattachment can
recover recorded state, but cannot reconstruct events the agent never supplied.

### What transfers to other harnesses

The [Codex app-server](https://learn.chatgpt.com/docs/app-server) v2 API separates a collaboration call from the thread
that can outlive it. Associate a prompt only with an explicit target or new thread ID. Loaded threads can report status
changes without a message. Use the thread, turn and item on the approval request. After a gap, `thread/read` can check a
known thread's status. `notLoaded` leaves its outcome unknown. With experimental APIs enabled, `thread/list` can filter
by `parentThreadId` for children or `ancestorThreadId` for descendants. Resuming the parent alone doesn't guarantee that
list or redelivery of child requests.

The [Claude Agent SDK for TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript) reports `local_agent` tasks.
SDK 0.3.292+ distinguishes runs of one `task_id` by `run_id`. Use `tool_use_id` for the call link when present. A
background task can outlive the call and report tools via `task_progress` without an assistant message. Use
`canUseTool`'s optional `agentID` for permission origin. With that SDK and Claude Code 2.1.203+, `reinitialize()` on a
running CLI can redeliver pending requests and refresh the background task set. The explicit pending-request list
requires 2.1.268+. Deduplicate by request ID. The snapshot excludes foreground work. Reset the set on CLI restart.

### Decisions before planning pinned rows

Continue the transcript and timing work on their own evidence. Revisit rows when the target version exposes ACP children
with current state. [Subagents stabilized](https://agentclientprotocol.com/announcements/subagents-stabilized) on
2026-11-20. Reassess before negotiating [ACP v2 Preview](https://agentclientprotocol.com/announcements/acp-v2-preview),
where clients must handle children even though agents still choose whether to expose them. Check support in the
integration (R-48XTJ) and handle child requests before advertising the capability. Don't require assignment links to
show a confirmed active child.

The alternative for review is whether a best-effort record of observed child activity would be useful even though it
can't say who's still working. The recommendation is to skip it. It would need an approved source of events. The
terminal opt-in doesn't authorize ACP setup (R-C30Z4). No workspace writes, trust changes, new Settings switch,
persistent plugin or edits to vendor configuration or records are authorized. A documented one-launch option that left
vendor state alone would avoid persistent installation, but wouldn't fix lost events. Bring any new setup or exception
to the maintainer before planning it.

## Review of antigravity-acp-interface-audit

- **Landed PRs:** [#5845](https://github.com/scode/farhelm/pull/5845/changes).
- **What was learned:** Completed ACP `execute` tool calls do not guarantee exit code 0 (only that the tool call
  finished), so `antigravity-acp-turn-transcript` keeps completed commands expanded by default. The audit also found
  that Farhelm's Antigravity adapter watches only the deprecated `modes` interface while ignoring ACP's newer
  `configOptions` `mode` option, sends mid-turn steering prompts by synthesizing a turn split and ignoring the earlier
  reply, and delivers Farhelm's system instructions through the undocumented `_meta.antigravity.systemPrompt.append`
  key.
- **Decision (2026-12-21):** **Continue** (`Status: open`), keeping `antigravity-acp-turn-transcript` and
  `antigravity-acp-turn-timing` moving, with explicit maintainer-approved exceptions to preserve working functionality:
  - **Keep mid-turn steering:** Do not remove mid-turn steering or switch to queueing prompts. Accept the discarded
    earlier prompt reply and mid-turn clock split until ACP v2 provides proper turn steering.
  - **Keep `_meta.antigravity.systemPrompt.append`:** Keep sending Farhelm's system instructions this way so basic
    instruction delivery does not break; migrate to standard ACP `systemPrompt` append later once Antigravity actually
    advertises support for it (tracked in `TODO.md` under `## Plan follow-ups`, outside this effort).
  - **Migrate mode observation/switching to `configOptions`:** Capture one focused TODO in `TODO.md`
    (`## Plan follow-ups`, linked to this effort) to read and set Antigravity permission modes through the
    non-deprecated `configOptions` (`id: "mode"`) interface instead of relying solely on deprecated `modes`.
  - **Ignore hypothetical defensive checks:** Do not spend work on the four non-active defensive items (reopen
    `sessionId` mismatch, `initialize` `protocolVersion` assertion, live-vs-capture conversation ID format gap, and
    missing-`currentValue` fallback).

## Review of antigravity-subagent-event-contract

- **Landed PRs:** [#5844](https://github.com/scode/farhelm/pull/5844/changes).
- **What was learned:** Neither ACP v1 nor Antigravity hooks support reliable live subagent tracking today: Google makes
  no commitment to emit ACP child updates even when opted in, and hooks can drop events on timeout, cannot attribute
  children to delegation prompts without parsing free text, offer no way to recover active children after reconnect or
  restart, and would require an unauthorized ACP hook setup (`R-C30Z4`).
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new subagent TODOs. Keep Antigravity subagent
  delegation visible as a regular tool call, skip any best-effort hook-based activity strip, keep
  `antigravity-acp-turn-transcript` and `antigravity-acp-turn-timing` moving, and revisit pinned subagent rows when
  Google documents live child state and reconnect recovery (or ACP v2) or when direct Codex support is planned.

## Review of antigravity-acp-turn-transcript

- **Landed PRs:** [#5848](https://github.com/scode/farhelm/pull/5848/changes),
  [#5849](https://github.com/scode/farhelm/pull/5849/changes).
- **What was learned:** The protocol-neutral turn header, exploration grouping, inline drawer expansion, and
  details-first approval/draft layout fit cleanly at the 720×560 minimum window with visible-only hotkey/click
  enforcement. Completed Antigravity commands stay open by default because ACP does not guarantee exit code 0 on
  completion (confirmed by the interface audit), while the confirmed-success folding path is ready for harnesses that
  supply explicit exit confirmation. Voice dictation later integrated its recording bar into the same permission/draft
  layout budget, so the brief's post-dictation voice-layout step is complete.
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new TODOs yet. Let `antigravity-acp-mode-config`
  land, then run the brief's opt-in live Antigravity trial before planning direct Codex support.

## Review of antigravity-acp-turn-timing

- **Landed PRs:** [#5855](https://github.com/scode/farhelm/pull/5855/changes),
  [#5857](https://github.com/scode/farhelm/pull/5857/changes),
  [#5858](https://github.com/scode/farhelm/pull/5858/changes).
- **What was learned:** Per-block reply ages (with local-time hover) and live/frozen turn, tool, and approval durations
  work cleanly across reattachment and supervisor restarts using checkpoint format 5 and protocol version 110, omitting
  unavailable times on replay and lost-output turns. Active voice recording shares the view's one-second clock when
  listening so its timer stays smooth beside a finished reply. Wall-clock elapsed durations still include time a
  Tensorlake sandbox spends frozen during an idle suspension, and sessions restored from pre-format-5 supervisors that
  dropped an oversized message mid-turn cannot reliably distinguish that loss from ordinary warnings.
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new TODOs yet. After `antigravity-acp-mode-config` is
  reviewed, run one opt-in live Antigravity trial (parallel tools, failed command, approval, `/clear`, reconnect) to
  verify real-world event cadence, pacing, and mode confirmation, then plan direct Codex support in one sitting as
  separate plans (core launch/interaction/recovery first, then richer Codex-specific activity/subagents). Keep pinned
  subagent rows deferred as previously decided.

## Review of antigravity-acp-mode-config

- **Landed PRs:** [#5860](https://github.com/scode/farhelm/pull/5860/changes).
- **What was learned:** Antigravity (ACP) permission modes now read and switch exclusively through ACP's `configOptions`
  (`id: "mode"`) across new sessions, Restart, reopened conversations, and `/clear`, with strict Guarded confirmation
  (`auto` or `default`) and best-effort keyword YOLO latching, while keeping formats 1–5 checkpoint adoption intact.
  Live verification against `agy acp` 1.6.1 during review confirmed no drift: the full Farhelm supervisor `acp_base`
  drift test passed (Guarded `session/new`, turn 1, Restart via `session/resume`, and recall turn; recorded run
  `8a0df925-9e62-4c95-96a5-dcae2db6ed79`), and a direct wire probe (Guarded and YOLO) confirmed `agy acp` 1.6.1 returns
  full `configOptions` with `id: "mode"` and `currentValue` on `session/new`, `session/resume`, `session/load`, and
  `session/set_config_option` replies (offering `default`, `accept-edits`, and `plan`; `auto` was unavailable on the
  test host without the OS sandbox, so Guarded confirmed `default`).
- **Decision (2026-12-21):** **Pause** (`Status: paused`) with no new TODOs. Every planned Antigravity piece of this
  effort is now on `main`; pause here so the maintainer can try the finished Antigravity (ACP) experience in real use
  and see what issues come up before moving on to direct Codex support.
