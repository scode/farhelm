# Refuse a direct agent's permission request when its details were in an unreadable message

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended, inside a checkout of `scode/farhelm`.

## Goal

When a directly integrated agent (Antigravity (ACP) today) asks for permission, Farhelm fills in whatever the request
leaves out from what the agent said earlier about that command or edit. If an earlier message was lost, Farhelm could
show an old command, an outdated diff or only a short title, and still offer Allow. Other plans, which land before this
one, make Farhelm cancel such requests after lost output, an oversized message, a partly unreadable one or too many
running tools. Two kinds of damaged message are left: a line that starts like a protocol message but is broken, and a
message about a tool that doesn't readably say which call it means. After this work Farhelm cancels requests after those
too, with a warning saying why. It also cancels a request that doesn't readably say which tool call it is about.

Acceptance criteria:

- After either kind of message, a permission request about a command or edit that was already running is cancelled until
  the agent itself reports the whole action again.
- After either, a request about a tool call Farhelm has not seen start, or one that names no tool call, is cancelled
  too, because the start may be what was lost. A tool call that starts afterwards can be asked about as usual. This
  lasts as long as it does after an oversized message, and survives a supervisor restart.
- The warning is true for whichever message was lost.
- A permission request whose own tool call ID is present but neither text nor null is cancelled with a warning, whether
  or not anything was lost. One with no ID, or a null one, works as today.
- A tool message without a readable call ID shows one notice per kind of message and no longer draws or changes a tool
  call in the conversation.
- Neither message withdraws a question already on screen, drops a pending setting change, makes the turn uncertain,
  fails a start or ends a `/clear`. During a `session/load` they don't affect the run that follows.
- A stray line that isn't JSON, such as a banner, changes nothing beyond today's notice.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:

  > **Refuse a direct agent's permission request when its details were lost.** The user could otherwise be asked to
  > allow a command or edit shown with old or missing details. Measure how often agents ask before reporting the tool,
  > since some legitimate requests will be refused too. Item 2.

- **The maintainer's decisions** (2026-12-22): cancel such requests, for these two kinds of message among others, and
  build only what the queued plans leave out. The measurement the entry asks for was done that day with Antigravity
  1.6.2 through Farhelm's supervisor: in two turns it made three permission requests (a command, a read and a file
  edit), each after it had reported the tool call with the same ID, though that is a small sample.
- **Repository rules**: see `## Spec compliance`.
- **Planner's choices**, open to challenge:
  - A line that starts with `{` but isn't valid JSON counts as a possible tool message. One known way to get there is
    half of an emoji escaped as `\ud83d` in a diff: `serde_json` refuses the whole line.
  - Reuse the saved cause for an oversized message, `ToolStateLoss::DroppedNotification`, and give its warning words
    that are true of both. A cause of its own would change a frozen saved type and could need another checkpoint format.
    All the user would gain is knowing whether the message was damaged or too large, and the notice shown when it was
    ignored usually says that already.

Background and evidence: `lore/2026-12-22-structural-improvement-assessment.md`, item 2. That file is a dated record.
Where it and this file differ, this file wins.

This plan runs after `acp-max-open-tools-eviction-guard.md` and `acp-diff-non-string-text-reject.md`. The first is the
last of the plans that build the guard this one uses (`acp-malformed-tool-call-field-parse.md`,
`acp-gap-stale-tool-actions.md` and `acp-overlong-tool-call-guard.md` land before it). The second makes the rule text
below about malformed diffs true.

## Out of scope

- Recovering lost details, or asking the agent to repeat them. ACP has no request for that.
- Showing `rawInput` or `_meta`. R-2G0T3 excludes them on purpose.
- An update with a readable ID for a call Farhelm doesn't know stays ignored, whether or not the rest of it can be read.
- What else a broken line might have been. If it was the answer to a prompt or a setting change, that request stays
  pending, as today (R-GB1W8).
- When the guard starts and ends for the other losses, and the checkpoint format. The plans above settle those.

## Implementation outline

The change is in `crates/farhelm-supervisor/src/direct_agent/acp.rs`. By the time this runs, `AcpDriver::on_dropped`
handles an oversized notification in a ready session outside a load: it clears `action` and `unshowable` on every
running call and sets `tool_state_lost` to `ToolStateLoss::DroppedNotification`. `on_request` then cancels a request
that names no running call, and a running call becomes known again when the agent's own update gives its whole action.

Move that step, its ready-session check included, into one method, and call it from two more places:

- `on_line`, for a line that starts with `{` (after whitespace) but does not parse. It still goes to `noise`, which
  stops showing notices after the third. A line that parses but isn't a usable message keeps today's behavior.
- `on_update`, for a `tool_call` or `tool_call_update` whose `toolCallId` is absent, null or not a string. It calls
  neither `start_tool` nor `update_tool`. Report it with `unhandled` (for example "tool_call without a usable ID"), so
  it shows once per kind (R-GB1W8), in any phase.

Change the warning for `DroppedNotification` to: "the agent asked for permission about a tool call whose details may
have been in a message that was too large or damaged; the request was cancelled". `cancel_permission` supplies the first
and last words. The variant keeps its name, since checkpoints hold it. Say in its doc that it covers any agent message
Farhelm had to ignore that may have reported a tool call, and cite R-2G0T3 for the effect.

In `on_request`, cancel a request whose `toolCallId` is present but neither a string nor null, with
`cancel_permission(id, "about a tool call whose ID Farhelm cannot read", out)`. Without this,
`acp-malformed-tool-call-field-parse.md`'s field-by-field reading, which doesn't count an unreadable ID as malformed,
could take the request for one that names no call and offer it with only what it gives. Check it after the checks that
come before the tool call is looked up, so that a request after a cancel is still answered without a warning (R-HCKBW),
and before the guard. If that plan's reader already cancels such a request, keep its path and only add the test.

## Expected complexity

- **Extends**: the step `on_dropped` takes for an oversized notification, one warning, and the checks that cancel a
  request in `on_request`.
- **Adds**: one private method holding that step, two calls to it, and one check of a request's own call ID. No new
  type, saved field, checkpoint format, stream message or desktop app change.
- **Touches**: `direct_agent/acp.rs` and its tests, the supervisor's direct agent `CONTRACT.md` and its HISTORY file.
- **Most likely to grow**: the tests.

It has become more complex than expected if it needs any of these: a new saved field, cause or format; a second parser
for broken lines; a change to `runtime.rs` or `DirectAgentDriver`; a timer, or a request that waits.

## PRs

1. `plan/lost-tool-details/01-unreadable-messages` — `fix: refuse approvals after an unreadable agent message`.
   - Tests in `acp/tests.rs`:
     - `an_unreadable_message_engages_the_lost_tool_guard`: for a line whose diff holds a lone `\ud800`, and for a tool
       message whose ID is absent, null and a number. An unknown call's request and one naming no call are cancelled
       with the new warning, and a running call's with today's warning that Farhelm did not keep its earlier details,
       also after a restore from the checkpoint. A call started afterwards is asked about, and so is the running one
       after a complete update.
     - `an_unreadable_message_leaves_everything_else_alone`: a waiting request stays, a pending setting change stays,
       and the turn isn't uncertain. During a `session/load` the opened run isn't affected.
     - `a_tool_message_without_an_id_shows_one_notice`: one per kind of message, and no tool call event.
     - `a_request_with_an_unreadable_call_id_is_cancelled`: a numeric ID, with nothing lost.
     - `output_that_is_not_json_keeps_requests_working`: a banner, and a line that parses but isn't a message.
   - Update the oversized message's tests to the new warning.
   - Spec: R-2G0T3 and R-GB1W8, the new tests in their `enforced_by`, and an entry in
     `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` with the maintainer's decision. A `fixed`
     changelog fragment. If the fragment of the oversized message's plan is still unreleased, extend it instead.
   - Remove the TODO entry.

## Validation

- `cargo nextest run -p farhelm-supervisor -E 'test(direct_agent::)'` through `scripts/record-test-run.py`.
- `python3 -B scripts/spec-for check`, the test-sleep check, clippy and formatting, per `.agents/validation.md`.
- Don't run live agent tests, the full workspace battery or GUI tests. Nothing in the app changes.
- A warning the user sees changes, so the plan-end user-facing text review applies.

## How to run this goal

- **Checkout.** Confirm that the nearest checkout is one of `scode/farhelm`. If not, stop and write nothing. Paths here
  are relative to its root.
- **Resuming.** Your working log is the record `plan/lost-tool-details`: find its `log.md` with
  `cargo xtask records path plan/lost-tool-details` once you hold the claim. If it exists, read it, check it against the
  open PRs and resume. Follow the `agent-resumeable` skill with that file.
- **Setup, blocking and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Do the work at your own model and effort. Don't send any of it to a weaker model or a lower
  effort, and don't load `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is active, stop it. Sub-agents
  at your own model and effort are fine where they save time. The sub-agents in `plans/AGENTS.md`, "Sub-agents this file
  requires" are exempt from this rule, the spec-compliance review among them.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin`, or on this plan's own open PRs when resuming,
  never on another plan's. PRs stay drafts, and you never merge. Reshape a PR that needs correcting instead of adding a
  correction on top.
- **Review gate.** Before finishing a PR, have it reviewed by an Opus agent at high reasoning effort, in a fresh
  context, with this charter: review the PR's changes for correctness (bugs, unhandled cases, broken invariants, wrong
  behavior against this goal's acceptance criteria), design (whether the shape fits the codebase and the goal, and
  whether a simpler one would) and idiomatic code; report findings to a named file, most severe first, each with the
  file, the quoted code, what is wrong and the smallest fix; edit nothing and touch no version control. Give it the
  checkout root, the commit range, this file and the findings path. For test changes also give it
  `.agents/test-authoring.md` verbatim. Launch it natively or with the `scode-harness-shellout` skill. Address the
  findings before moving on.
- **Complexity gate.** `## Expected complexity` says what this work should take. When finishing it appears to need
  significant complexity beyond that, stop building that part and block for the maintainer's assessment. Judge by kind,
  never by line count: a new mechanism or persistent state, a new protocol or saved-format change, a compatibility
  layer, a second copy of something that exists, a rule that every caller now has to remember, a change spreading into
  modules the outline doesn't name, or repeated review findings on the same part. More code of the expected kind isn't a
  reason to block, and neither is a small helper. Before blocking, have a fresh-context sub-agent at your own model
  check that the need is real and that no existing facility or simpler design would do; if one would, use it and log a
  DECISION. The block says what the plan expected, what turned out to be needed and why, the simplest way to do it, what
  a smaller version would leave out, and your recommendation. Finish independent parts first. **This block needs the
  maintainer's own authorization** (`AGENTS.md`, "Unattended runs"). Say so in its first line. The landing monitor must
  leave it for the maintainer (`plans/.agents/landing.md`, "Answering blocks").
- **Resource watchdog.** Before the first delegation or build, start the `scode-build-goal` skill's `scripts/watchdog`
  as that skill's "Resource watchdog" section describes. Put its status file at
  `farhelm-plan-lost-tool-details-watchdog.json` in the parent directory of the checkout. Run its `check` before each
  heavy launch, act on shortages, and stop it at the end.
- **Decisions.** Log each consequential choice in the working log as DECISION, with the alternatives.
- **No questions.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
  and log a fork that stays within this goal. When something needs a decision only the maintainer can make (a wider
  scope, a weaker guarantee, a rule change not listed below), block as `plans/.agents/executing.md` describes. Things
  worth knowing and possible follow-ups go in the report.
- **Conventions.** Commit messages, changelog fragments, code rules and documentation follow `AGENTS.md`. Don't edit
  user docs pages. Leave a pointer in `website/docs-notes.d/` only for something a docs writer could miss.

## Done

The PR above exists as a draft, has passed its review gate, and meets the acceptance criteria. The latest `## Decisions`
entry, if any, is satisfied. Delivering the report is your closing step, not part of the goal.

## Spec compliance

Checked again during execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). Follow-ups to a
review go by `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that isn't listed here and needs
the maintainer is a block.

### Must honor

- R-5B6V2: a request that comes before its call's start names the ID that start then joins. Stays true when nothing was
  lost.
- R-N40W8: the ask bar shows the exact action, untruncated.
- R-ZE9PQ: an ignored notification doesn't mark the turn uncertain.
- R-BN9KY: agent output is untrusted.
- R-S4ME6: a superseded turn's running calls carry over, so superseding must not end the guard.
- R-HCKBW: a request after a cancel is still answered cancelled without a warning, ahead of the guard.
- R-BWGME: neither message ends a `/clear`.
- R-A6JEC: a finished load forgets the replayed calls, and requests during it are refused.
- R-AE47K, R-HADPJ, R-FTVTY: the saved state keeps its fields and causes, so its format doesn't change.
- R-PS4ZX: saved state and each step's messages stay bounded.
- R-SMCM7, R-4DGJ9: record the maintainer's decision, and reconcile every contract the change touches.

### Must change

R-2G0T3 governs approvals (wording approved by the maintainer on the third page). It carries what the maintainer
approved on 2026-12-22, fitted to the rule as the queued plans leave it, and one new cause, a request's own unreadable
call ID. "Current text" is that later text where it says so.

- **R-2G0T3**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`:
  - New paragraph after the one ending "so it cannot tell whether the request's title hides it.": "A `tool_call`, or a
    `tool_call_update` for a call the driver remembers, whose title, paths or body cannot be read in full leaves that
    call's action not kept. In a ready session, outside a `session/load`, two more messages have the effect of a
    notification dropped past 4 MiB, since the driver cannot tie them to a call: a line that starts as a JSON object but
    does not parse, and a tool message without a readable call ID. After them no running call's action is kept, and a
    request that names no running call is answered cancelled, with a warning, since its call's start may be what was
    lost. Accepted gap: an update for a call the driver never saw start is ignored, readable or not, so while the
    lost-tool-state guard is off a request about that call shows only what the request gives."
  - Current text: "content it cannot show (a terminal, an image)". New text: "content it cannot show (a terminal, an
    image, a diff whose new text is missing or not text, or whose old text is neither text nor null)".
  - The same sentence. Current text: "more than 512 paths or parts, more than the bounds above". New text: "a tool call
    ID that is neither text nor null, more than 512 paths or parts, more than the bounds above".
  - Current text, from `acp-max-open-tools-eviction-guard.md`: "(naming whether an output gap, a dropped oversized
    notification, or an evicted running call caused the loss)". New text: "(naming whether an output gap, a message that
    was too large or damaged, or an evicted running call caused the loss)".
  - Summary. Current text, from `acp-overlong-tool-call-guard.md`: "a live notification dropped past 4 MiB in a ready
    session clears kept actions and engages the lost-tool-state guard alongside its warning". New text: "in a ready
    session a live notification dropped past 4 MiB, a broken JSON line or a tool message without a readable call ID
    clears kept actions and engages the lost-tool-state guard alongside its warning". If the eviction plan reworded this
    part, make the same addition to its words.
- **R-GB1W8**, same file. Follows from R-2G0T3 (wording approved by the maintainer on the third page).
  - Current text: "Output on the protocol stream that is not a protocol message is noticed a few times and otherwise
    skipped." New text: "Output on the protocol stream that is not a protocol message is noticed a few times and
    otherwise skipped, except that a line that starts as a JSON object but does not parse can also make later permission
    requests be cancelled, as can a tool message without a readable call ID, which is noticed once per kind (R-2G0T3)."
  - Summary. Current text: "non-protocol output is noticed a few times then skipped (detail)." New text: "non-protocol
    output is noticed a few times then skipped, though a broken JSON line can make later permission requests be
    cancelled (R-2G0T3; detail)."
- **`enforced_by`**: the new tests go to R-2G0T3, and `a_tool_message_without_an_id_shows_one_notice` and
  `output_that_is_not_json_keeps_requests_working` to R-GB1W8 as well.

### Concern checklist

- Supervisor wire (R-3BX7G): no. No stream message, field or refusal shape changes.
- Terminal and agent host wire (R-6D400): no. The checkpoint format stays.
- Release site and web (R-RDJKN): no.
- Persisted state (R-ZM4W8): yes, meaning only. The saved cause for an oversized message now also covers damaged ones.
  No format change: a build that knows only the narrower meaning still refuses the same requests, and only its warning
  is less exact.
- Running sessions (R-QMPWJ): no. An older checkpoint is read as before.
- Installer and updater layout (R-C5698): no.
- What survives a restart: yes. The guard does, through the existing saved field.
- Trust decision: yes, approvals (R-2G0T3). The change only refuses more, and never offers Allow where today's build
  doesn't.

## Release note

No release note needed.
