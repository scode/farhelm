# A repeated tool-call start blanks the kept action, so Allow can be offered without the command

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that a permission question shows the whole action being approved, and that it refuses the question when
it does not know the action. If the agent reports a still-running tool call's start a second time without its details,
Farhelm forgets the command or diff it was told earlier, or stops treating the action as unknown. The next question
about that call can then show only a short summary with Allow enabled.

## Details

Bucket: `high`. Approving an action that is not shown would be `highest`, but no evidence was found that the shipped
agent repeats a start with fields left out. A capture showing it would move this to `highest`. Two of three reviewers
suggested `high` and one `other`; the higher one is kept because a safety rule is broken in shipped code.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-acp-3/f1`, `sup-direct-acp-2/f6`, `sup-direct-acp-4/f2`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: No cover found; R-2G0T3 contradicts the code rather than accepting it. FILTER.md's
unestablished-route filter was not applied because a stated rule is broken, although no capture shows an agent sending
such a message. The queue's trailing-upgraded-checkpoint-keeps-misread-approval-details.md and
trailing-old-checkpoint-output-gap-ignored.md have the same consequence by other causes.

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:4353`.

Source analysis, not executed. start_tool (acp.rs:4347-4384) reuses the entry when running_call(key) hits, then always
calls note_report(index, Some(&CallAction::default()), fields) at acp.rs:4353. CallAction::merged (acp.rs:5796) returns
Some for any base, so omitted title, locations or content become empty instead of staying as last reported, and the rule
that every field must be given for an unknown action (base None) never applies on this path. (1) t1 starts with a
command title or a diff body; a repeated tool_call for t1 omits it; a request for t1 titled 'Run' then finds no kept
title or an empty body, so on_request (from acp.rs:3789) adds no leading own title and holds the request showing 'Run'
alone. (2) After a dropped over-4 MiB notification or a broken JSON line (lose_kept_actions), or after unshowable
content, t1 runs with no action and requests about it are cancelled. A repeated tool_call carrying only a title makes
the action known with an empty body and clears unshowable, so the next request is held although the driver never got the
whole action. running.is_some() also skips the tool_state_lost check. R-2G0T3 (direct_agent/CONTRACT.md) says such a
request 'is cancelled whatever fields it gives, until the agent's own update gives the call's whole action again', and
that an omitted field 'is what the agent last reported for that call while it runs'. The start_tool doc (acp.rs:4337)
says a start 'describes the call afresh', a field left out being empty; the reviewer found no rule text for that.
farhelm-proto's direct_agent/CONTRACT.md:145 calls a repeat 'that call reported again'.

Tests: none asks permission after a sparse repeat. running_calls_keep_their_actions_within_a_budget (acp/tests.rs:8913)
repeats a start with title and content; after_a_dropped_notification_a_call_needs_its_whole_action_again (11092) tries
only a sparse tool_call_update; a_start_is_the_running_call_again (3561) checks IDs only;
only_the_first_start_and_first_separate_finish_date_a_call (near 3430) feeds repeats holding only an ID and a status, so
the driver is meant to take them, but checks times only.

Verify: add a sparse repeated tool_call to test 11092 before the 'partial' ask.

Fix: for a repeated start pass the call's kept action as base (None when not kept), as update_tool does; keep the empty
base for a new call only. If an omitted field on a repeat should mean empty, write that into R-2G0T3 and still require
title, locations and content after a loss.

Evidence sought for the premise: CONTRACT/harness-antigravity.md, antigravity.rs, efforts/direct-agent-experience.md
(its ACP audit near line 2246), docs/harness-drift-tests.md, .agents/real-agent-tui.md and the commit messages of
e51fdf7e1 and c6388d65a. None says whether agy acp repeats a running call's start, or with which fields. A captured agy
acp stream would settle it.

A separate matter is a request giving its own body in place of the call's (acp.rs:3966), which R-2G0T3 specifies. Here,
fields nobody gave are treated as reported empty, which no rule states.

Suggested bucket: high. The consequence, approving an unseen action, would be highest, but no evidence was found that
the shipped agent sends such a message; that evidence would move it. Confidence: likely; the code path and rule text are
confirmed from source, the unverified premise is the agent's message.

possible_cover: R-2G0T3's accepted gaps cover rawInput/_meta and updates for calls never seen to start; neither covers
this.

Two other reviewers traced the same path independently and add:

- A third route needs no duplicate start, only the order R-5B6V2 expects (request before start). A permission request
  that brings the command as content starts the call (`on_request`, `start_tool`, then `keep_action`). The agent's own
  `tool_call` for it, giving a title alone, then replaces the kept content with nothing, so a second request that gives
  no content no longer shows the command.
- The second route also applies to a call adopted from checkpoint format 1 or 2. R-AE47K repeats R-2G0T3's requirement
  for adopted calls, and `note_report`'s own doc says only a message giving the whole action clears the mark.
- After a repeat without a title, `on_request` keeps the request's summary as the call's own title from then on. The
  drawer is announced again with the same emptied fields, so the action is not visible there either. A
  `tool_call_update` leaving the same fields out would have kept them, since `update_tool` uses the kept action as base.
- R-2G0T3 defines the own title as the one the agent's messages 'last gave it' and lets a request's title stand in only
  'for a call no such message has given a non-empty title', which is not this call. R-N40W8
  (`CONTRACT/direct-agents.md`) wants 'the exact command, path or diff the agent asks about, untruncated'.
- `a_call_a_request_started_keeps_that_requests_title` (`acp/tests.rs:7636`) never sends the agent's start.
  `crates/farhelm-fixtures/src/fake_acp.rs` never repeats a `tool_call`, the drift suite's `acp_base.rs` records no
  `tool_call`, and the 2026-12-10 probe of `agy acp` 1.5.28 in `spec-lore/HISTORY.md` says nothing about it. A wire
  capture around one permission question would settle the premise.
- An alternative fix is to keep no action when a repeat leaves out something the call had, so the request is cancelled
  with the existing warning.
