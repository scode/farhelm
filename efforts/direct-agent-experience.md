# Make a direct agent turn easy to follow

Status: open

When I return to a session, I want to see what the agent is doing, who needs me and how long I've been waiting. Start
with Antigravity (ACP). Once the basic experience works there, add direct Codex support to the same surface. Keep the
existing terminal modes available. Claude Code informs design decisions only. A direct Claude Code integration and child
conversation history are out of scope.

Use [the animated turn](https://snippets.scode.org/s/agent-turn/) to judge density and pacing. The choices here override
the demo, including its expandable child conversations. The recording, example agents and timings are illustrative.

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
