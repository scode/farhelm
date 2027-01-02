+++
summary = "Direct-agent stream format: how a directly integrated agent's session reaches its viewer as protocol-neutral events and what the viewer sends back; 't'-tagged JSON in both directions, decode bounds, the prompt size and prompt-queue bounds, attachments as host paths, how a viewer draws a diff."
depends = ["crates/farhelm-proto", "crates/farhelm-proto/src/grid"]
implements = ["checkouts","direct-agents","durability-and-upgrades","security","session-view","sessions-restart"]
implements_rules = ["R-MC1DX", "R-7SXR6", "R-H7VBZ", "R-ADNGT", "R-D2MYX", "R-QJB3P", "R-YA7TT", "R-B7Q33", "R-X3YRS", "R-P951M"]

[[owns]]
path = "crates/farhelm-proto/src/direct_agent.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "R-5B6V2's detail states each accepted case in which lost output can give a call a new id or a shared one; R-6A50T's the run a snapshot names, what a viewer may rely on across a reattachment, and the action each pending request carries; and R-BGGMT (how a viewer draws a diff, which the supervisor's reduction of a diff relies on) the version-skew and byte-exactness terms it needs. Its home is here because both the supervisor and the desktop depend on this module, and splitting the stream's rules would need a new submodule; together they take the file past 15 KB after meaning-keeping trims were spent."

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "R-Q6JN1's summary names who may write a prompt's recording list, that the agent never gets it and what its absence means, beside the snapshot and prompt-bound terms of R-6A50T and R-7KWMV and who makes, returns and never sees a prompt's ID (R-QEZRK). R-MG4R6, R-6A50T, R-77XBE and R-7KWMV also cover form questions. R-BGGMT also says how a shortened diff is marked and counted. Together the summaries come to about 4.8 KB, over the 2.5 KB cap"
+++

# Direct-agent streams

How a directly integrated agent's session reaches its viewer: the supervisor speaks the agent's protocol and sends what
the agent does as `DirectAgentOutput` events; the viewer sends `DirectAgentInput` messages for what the user does. The
types and their bounds are in `crates/farhelm-proto/src/direct_agent.rs`. Which attachments carry this stream rather
than a grid is R-HJEGZ.

## Summary

**What the stream carries**

- R-MG4R6: Protocol-neutral events and inputs carry keyed text changes, tool outcomes with reported command exit codes,
  phase, held prompts, the pending change (what the supervisor waits for between turns), live changes to each, the
  prompt record, undelivered prompts and save notices, a stop by target, the refusal of any viewer input (always told
  apart from a warning the conversation keeps, and a refused clear from any other), linked child activity and
  permissions, blocking and nonblocking forms with actions, consent requirements, answers and resolution, lost turn
  continuity (live signal and retained `OutputLost` warning) and one fixed Restart information notice text. Optional
  reply, tool, permission, question and turn-finish times are live observations only (Unix ms, omissions in detail).
  Timing never identifies an approval or a question. Only explicit live support offers manual Compact. Target a known
  run and conversation, never a prompt. Use a fresh request ID (1–64 UTF-8 bytes) for the request, its Stop target, the
  initiating viewer's refusal and the accepted operation in metadata. Each live metadata update replaces the operation
  and optional context reading together. Refusal changes neither. Never restore the old reading on an uncertain outcome.
  Include the source of every estimate. Tokens used and capacity are unsigned 64-bit counts with positive capacity and
  usage at most that capacity. Absence clears the reading. Omit it during compaction and before displacing other data
  (budget for the largest pair with the longest source tag). Metadata distinguishes waiting, splitting and steering,
  advertises audio support and keeps pending next-turn choices separate from current settings. A prompt can explicitly
  queue or target a turn. Selection phase and an unverified model and effort are optional display fields. Their presence
  can also block Compact. An unverified pair leaves current model and effort unknown. A bounded live permission offer
  carries exact choices, timing, evidence and a viewer binding. Correlate typed changes and refusals by request ID.
- R-5B6V2: Replies and thoughts have supervisor-minted item IDs and increasing revisions for appends, atomic
  replacements and withdrawals. Each tool call gets a unique supervisor-minted `id` across `/clear`, Restart, and lost
  output (pre-format-3 checkpoints and lost-output cases in detail); a start matching a running call's agent ID keeps
  its `id` unless an output gap retired that call.
- R-119V8: A viewer's `new_conversation` input asks the driver to open a fresh conversation (R-BWGME); it carries no
  fields.
- R-W3HK1: Each message is one `t`-tagged JSON object in one data frame, in both directions; the format follows the
  protocol version, like the grid's (R-D8EV6).
- R-6A50T: Attach sends one snapshot, then the whole prompt record and undelivered list through `last`, then
  `ReplayComplete`, then live events. The snapshot names the run (input reaches only it, `unknown` matches none),
  conversation number, whether the latest reset was unexpected, phase, state, active turn's fixed start and uncertainty,
  held prompts with their prompt IDs and what each waits for, sent prompts still to be shown as unread, the pending
  change (including whether a clear has switched to its new conversation), pending requests with exact actions (times as
  space permits, older checkpoints in detail), waiting questions whole and bounded transcript (while starting or failed,
  a bounded prefix of this run's checkout notices still in the supervisor's transcript is pinned before the newest
  suffix). No nested snapshot, replayed phase, queue, unread list, pending or uncertainty change, live question,
  refusal, prompt record or save notice. Replay and adoption never date history (ordering in detail). Supply Compact
  support and the running operation or its outcome in snapshot metadata. Never replay a Compact operation (retention in
  detail). Supply the current run's context reading with its estimate source (R-MG4R6) when available and space permits
  without displacing other data. Absence clears any prior reading. A steer joins an open turn without another start. An
  agent can start a turn without a prompt. Claude echoes before the turn starts, independently of pickup. Codex echoes a
  start on acceptance and a steer once Codex adds it to the conversation, inside the turn. The record identifies prompts
  in the open turn and distinguishes a refusal from uncertain delivery. The snapshot carries current child activity. Its
  updates never enter the transcript. Include current permission evidence, eligibility and pending request state.
- R-BGGMT: A viewer shows a supplied patch with its file operation and proposed, applied or failed status. For a pair of
  file versions it draws changed lines only. The supervisor drops only byte-identical surrounding lines so both draw
  identically (R-2G0T3), and shortens a tool call's diff, never a permission request's, only within its changed lines,
  marking that diff `truncated`. If any diff is marked or any part omitted, send the whole edit's line counts when
  known, even if no diff remains. Otherwise omit the totals. Changing the drawing, the counting or the reduction bumps
  the protocol unless every desktop at that version still draws and counts the same lines (detail).
- R-Q6JN1: A prompt can list the recordings Farhelm's dictation attached to it (which attachment, audio length, byte
  range of the inserted instruction). Only the app that captured the audio creates this list. The agent never gets it.
  No list means the origin is unknown. Every field is bounded (detail). Claude (Farhelm) refuses prompts with a nonempty
  list.
- R-QEZRK: Each prompt has a unique ID made by the sending app or, for a launch's first prompt or another agent's, the
  supervisor. The queue, echo, refusal, stop, save notice, record and undelivered list use that ID (older prompts and
  replay in detail). The supervisor refuses an ID still in its record or undelivered list and never gives the ID to the
  agent. On a fresh create the first prompt's ID is `initial-` followed by the prompt record's ledger ID.

**Decoding and bounds**

- R-77XBE: Decoding is hardened as the grid's is (R-29ZYE): length before parsing, objects only, unknown `t` refused,
  every identifier, label and list bounded (a permission request or a choice offers at least one option, a question asks
  at least one field, a permission request has no shortened diff or settled patch, and an event without a body has no
  counts for one); identifiers refuse control characters. Apply the Compact ID bound. Reject unknown Compact target
  runs, statuses and context sources, and any reading alongside a running Compact (R-MG4R6). A question's handles,
  answers and defaults are checked against its form (detail). Refuse a prompt that both queues and steers. A
  consequential form requires explicit answers. A choice can offer custom text in place of a selection. Pinned children
  have distinct positive keys. An unverified selection requires a model ID and can include an effort ID.
- R-7KWMV: An output message is at most 1 MiB and an input message at most 64 KiB; an encoded prompt is held to 60 KiB,
  strictly below the input ceiling (R-4DZA6), by the composer and the supervisor both, and so is an encoded question
  response. The prompt queue (including intent and steer target), record, unread list, undelivered list and all pending
  questions have shared bounds (detail). Pin at most three children.
- R-MQ6EB: A prompt's attachments are at most 32 absolute host paths of at most 4096 bytes without control characters
  and never file contents. For Codex (Farhelm) the supervisor verifies they are completed uploads of this session.
  Claude (Farhelm) gets quoted paths as text only.

## Rules

### R-MG4R6: Protocol-neutral events

Validate the whole offer before display filtering. Limit it to 32 choices and 16 KiB encoded. Reject missing or
duplicate IDs. Duplicate labels need an explicit pick. Carry pending identity and dispatch state separately from current
evidence. Give separate reasons for refusing a choice and refusing a clear that restores permissions. Only the typed
helm route can apply a live permission choice. Generic mode or configuration input conveys no such consent.

The direct-agent stream carries keyed reply and thought changes, tool calls with a coarse kind and a diff, patch or text
body, where an event with a body can mark its diffs as shortened and carry the whole edit's line counts and the number
of parts left out (R-BGGMT, R-77XBE), a plan, permission requests with option IDs and labels, questions that ask the
user to fill in a form, turns with a stop reason (including `superseded` when a newer prompt overtakes an open turn and
`blocked` when the agent's own hook refused or stopped the prompt), the session's advertised modes, configuration
options (model, effort and others) and commands, its mid-turn policy, notices (checkout preparation, information,
warnings, errors, and the refusal of any other input of a viewer that has no ID to name), an output gap, the user's
prompt as sent or as a load replays it, the refusal of a prompt, Clear or Compact, the prompts waiting for the agent
with each change to them (a queue update), the sent prompts without a sign of a read with each change to them (R-6A50T),
what the supervisor waits for between turns (an unanswered mode or setting change, or a conversation clear) with each
change of it, the agent's exit, and the phase of its protocol session with each change of it. The experimental callout
is the viewer's own, not an event.

The supervisor advertises `mid_turn_behavior`. With `wait` (the default) a prompt waits until the turn ends. With
`split` it supersedes the turn. With `steer` the viewer can direct the prompt to the open turn (R-6A50T). A viewer
choosing Queue sends `intent: "queue"` to wait for a new turn. Omission means `default`. For each configuration option
`current` gives the confirmed value when known. While an unverified attempt is shown, the model and effort in `current`
are unknown placeholders. Optional `pending` gives the choice for a new turn, including one sent and still awaiting
confirmation. A steer does not apply that choice. Only `audio_supported: true` advertises support for audio on an
immediate send. A prompt that waits can reach another model, so the supervisor checks support at delivery.

On snapshots and live updates `SessionMeta` can qualify the pending selection with `selection_phase` (`next_start` while
unsent or `checking` once sent). It can also show an unverified attempt separately from both `current` and `pending`.
Both fields default to absent. Older viewers can ignore them. Use them for display and to refuse Compact while a choice
is pending or unconfirmed (R-KYVNC). Never use them to authorize dispatch or permissions, establish media eligibility or
persist a choice. The driver checks its own settings before dispatch.

Only `compact_supported: true` offers manual compaction. An advertised agent command with the same name is independent.
The viewer sends `compact` with the snapshot's known `run` and `conversation` (zero for the initial conversation) and a
fresh `request_id`, without any prompt or command text. This asks to summarize the same conversation. Never advance its
number for Compact. Require an ID of 1–64 UTF-8 bytes without control characters wherever it occurs, including in a Stop
target, refusal or accepted operation. Recheck the target on receipt (R-HCKBW).

Each live metadata update replaces `compact` and `context` together. An accepted operation carries the request ID and a
status of `running`, `succeeded`, `failed`, `uncertain` or `stopped`. Only the initiating viewer can settle its draft by
that ID. While running omit context. On success supply any new reading in the same update as the outcome. Absence clears
the reading even on success. Never reinstate the old reading on an uncertain outcome.

A reading holds tokens used and capacity as unsigned 64-bit counts from one observation. Reject a zero capacity or usage
above capacity on decode. Omit `source` for an ordinary report. Include `codex_estimate` or `claude_estimate` for an
estimate (R-3VV6W). A source change alone changes the reading. Omit counts and source together before displacing any
other data, budgeting for the largest pair with the longest source tag (R-ZE9PQ).

A viewer learns what became of its prompts from the record on attach and from live events. `PromptsSaved` names the
prompts first saved as waiting or sent and gives the number accepted at that checkpoint (R-650Q4). It also names a
prompt when a checkpoint first holds its entry in the undelivered list. An echo, queue update or addition to the list
alone does not establish that the supervisor could recover the prompt after a restart.

A permission request with `child: true` comes from a linked child. It does not hold up prompts to the root. A form with
`blocking: false` neither puts the session in Waiting nor holds up prompts. A form with `submit_only: true` has no
Decline or Cancel action. A form with `consequential: true` can grant consent and requires explicit answers and a
separate Submit with the scope visible (R-YC4WY). Omission means a root request or a blocking form with all three
actions and ordinary answers.

The child roster carries current observations only. Each row gives the child's key within this run, label, optional
assignment, state (running, waiting, unknown, interrupted or failed) and optional start of the current interval, dated
like other live observations. The assignment can include the latest reported progress for that run, even when the
original assignment is unknown. The key conveys no authority to address the child. `overflow` counts additional rows.
`background_count` counts confirmed running children, including hidden ones, and commands that outlived their turn. A
waiting child alone contributes nothing. With `incomplete` set, zero confirmed workers cannot establish inactivity.

A form has a message, optional title and description, and ordered fields that each take text, a yes or no, an integer, a
number, or a choice with the constraints and defaults the agent gave (R-77XBE). A field left out was not answered, which
differs from an empty text, a false, a zero and an empty selection. `QuestionRequested` is live only: the snapshot
supplies the questions still waiting (R-6A50T). `QuestionResolved` ends the wait and is kept in the transcript. It says
whether the user answered, declined or cancelled, or the question was withdrawn unanswered, and an answered one holds
the whole form and the answers, so history needs no earlier event to show them. `QuestionResponseRefused` is live only
and goes to the one viewer whose response was refused. It names that response by the submission ID the viewer made for
it and leaves the question waiting unless a `QuestionResolved` says otherwise. A refused `/clear` has no ID. It is named
by a message of its own, `ClearRefused`, which is live only and goes to the one viewer that sent the command. Before
acceptance only the initiating viewer gets `CompactRefused`, with that attempt's request ID and the reason. It leaves
the operation and reading unchanged. For all remaining refused inputs the viewer gets a live `InputRefused` notice
without a submission ID. No warning the conversation keeps has that kind, so a viewer can tell the two apart.

The supervisor dates live observations in Unix milliseconds. An absent optional time means unknown. Never fill it from
viewer receipt, load replay, journal catch-up or a synthetic close on Restart. A reply block takes its last
`AssistantTextDelta.observed_at_ms`, even when absent. Splitting a delta preserves its observation on each piece. Later
work leaves the block's time alone. A replacement takes its own observation by the same rule.

`ToolCallFinished.outcome` reports how the call ended. For a command, `exit_code` carries the signed 32-bit exit code
when reported. Omit it when unknown, even on completion. The viewer needs to distinguish a command that completed
without reporting its exit code from one that reported zero or a failure.

A tool first reported complete has neither `ToolCallStarted.started_at_ms` nor `ToolCallFinished.finished_at_ms`.
Reporting a running call again (R-5B6V2) keeps its original start, even if undated or trimmed, and can supply its first
live finish. A tool cancelled solely because the turn ended, the agent ended, its protocol session failed or was lost, a
load replay finished, or output was lost has no observed finish, even when that happens live. The agent's end and a
failed or lost session cancel every running tool the supervisor still tracks (R-2G0T3), with or without an open turn. A
tool reported only by a `session/load` replay that is taken back (R-A6JEC) leaves with the replay and gets no finish.
Duplicate finishes never revise the measured duration. `PermissionRequest.requested_at_ms` and
`PermissionResolved.resolved_at_ms` date the wait. A withdrawal ends it without implying the user answered.
`same_ask_content` compares every request field except the time, including option order (R-N40W8).
`QuestionRequest.requested_at_ms` and `QuestionResolved.resolved_at_ms` date a question the same way, are live
observations only, and never identify it: its `request_id` does.

The supervisor ends an overtaken turn (`superseded`) itself, without waiting for the agent's answer, and always leaves
`TurnFinished.finished_at_ms` absent, even live. `TurnUncertain` names an open turn whose continuity was lost; from then
on the turn has no measurable duration, and even a live completion or cancellation leaves `TurnFinished.finished_at_ms`
absent for that turn. The `OutputLost` warning marks the loss in history so a viewer can distinguish earlier activity
from later reports. An ordinary warning carries no such meaning.

The phase is where the agent's protocol session stands, whatever protocol it speaks: starting (prompts are held until it
is ready, though any sent as it becomes ready are relayed before the move is told: R-6A50T), ready, failed (the run
failed before its conversation could take a prompt, and it takes none) or lost (it opened, then could not be kept while
the agent still ran: its protocol stream ended, or the agent broke the protocol). It is the session's state, not its
activity: a turn, a permission request or a fresh conversation all happen while it is ready. It moves from starting to
ready or failed, and from ready to lost or failed; which step of which protocol makes each move is the supervisor's
(R-ZE9PQ).

A Restart's line between the carried transcript and the new run is an information notice whose text is the stream's
shared constant (`RESTART_SEPARATOR`), not an event of its own, so a viewer finds where the current run starts by that
text. The supervisor writes it, and reads it to keep the current run's checkout notices across a load's replay
(R-A6JEC). It is kept in checkpoints, so changing the text would leave earlier runs' lines unrecognized.

The viewer can send a prompt, stop what it was shown (R-HCKBW), answer a permission request, respond to a form with an
offered action (`respond_question`), change the mode or a configuration option, ask for a fresh conversation on the
running agent (R-119V8) or compact the current one. It can also send several prompts as one group: a `hold_prompt` for
each but the last, holding the fields of `send_prompt`, then an ordinary `send_prompt`. The supervisor starts nothing
before that last one (R-ACCKR). Each is answered by its own ID.

A stop names a turn, a prompt, a permission request, a pending change or a running Compact. A stop by Compact ID applies
only to that operation. A stop aimed at a queued prompt takes it back if it still waits and never cancels a turn. One
aimed at a prompt still on its way stops the turn it started or joined if still open. If the prompt waits instead,
`if_waiting` says to take it back or to stop the older turn it names. With no `if_waiting`, a waiting prompt and the
older turn are both left alone. When `if_waiting` names the open turn of an unanswered steer, stop that turn regardless
of whether the steer is accepted.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::permission_choices_belong_to_one_live_offer,
test:crates/farhelm-proto/src/direct_agent/tests.rs::compact_requires_a_known_target,
test:crates/farhelm-proto/src/direct_agent/tests.rs::compact_id_is_bounded_everywhere,
test:crates/farhelm-proto/src/direct_agent/tests.rs::compact_state_and_context_travel_together,
test:crates/farhelm-proto/src/direct_agent/tests.rs::largest_context_includes_the_longest_source,
test:crates/farhelm-supervisor/src/direct_agent/claude/tasks.rs::progress_belongs_to_one_run,
test:crates/farhelm-supervisor/src/direct_agent/claude/tasks.rs::progress_without_an_assignment,
test:crates/farhelm-proto/src/direct_agent/tests.rs::every_output_variant_round_trips,
test:crates/farhelm-proto/src/direct_agent/tests.rs::selection_labels_are_optional_on_snapshots_and_live_updates,
test:crates/farhelm-proto/src/direct_agent/tests.rs::ask_content_excludes_only_the_observation,
test:crates/farhelm-proto/src/direct_agent/tests.rs::command_completion_preserves_unknown_exit,
test:crates/farhelm-proto/src/direct_agent/tests.rs::every_stop_reason_has_a_pinned_wire_tag,
test:crates/farhelm-proto/src/direct_agent/tests.rs::shortened_edits_round_trip,
test:crates/farhelm-proto/src/direct_agent/tests.rs::whole_edits_omit_default_fields,
test:crates/farhelm-proto/src/direct_agent/tests.rs::context_is_additive_in_snapshots_and_live_metadata,
test:crates/farhelm-proto/src/direct_agent/tests.rs::context_is_checked_on_both_metadata_paths,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::a_refused_prompt_is_named_and_other_refused_input_is_a_notice,
test:crates/farhelm-proto/src/direct_agent/tests.rs::every_output_variant_is_covered,
test:crates/farhelm-proto/src/direct_agent/tests.rs::mid_turn_policy_and_audio_are_explicit,
test:crates/farhelm-proto/src/direct_agent/tests.rs::pending_choices_have_the_same_bounds_as_current_choices,
test:crates/farhelm-proto/src/direct_agent/tests.rs::queue_and_steer_are_mutually_exclusive,
test:crates/farhelm-proto/src/direct_agent/tests.rs::the_phase_is_pinned_and_required,
test:crates/farhelm-proto/src/direct_agent/tests.rs::the_restart_separator_text_is_pinned,
test:crates/farhelm-proto/src/direct_agent/tests.rs::every_input_variant_round_trips,
test:crates/farhelm-proto/src/direct_agent/tests.rs::json_shape_is_pinned,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::the_json_shape_of_a_question_is_pinned,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::values_that_look_empty_survive_the_wire,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::a_resolved_question_is_self_consistent,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::after_a_gap_only_a_call_started_since_can_be_asked_about,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_call_started_between_turns_ends_with_the_run,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_agent_ending_during_a_load_reports_no_endings_for_replayed_calls,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_call_left_open_by_a_failed_resume_and_load_reads_cancelled,
review

### R-5B6V2: A tool call's ID

The same identity requirement applies to replies and thoughts. Each has its own supervisor-minted `item_id`, distinct
across the session's runs and conversations. The agent's own ID never reaches the viewer. Checkpoint adoption preserves
these keys and supplies stable keys for earlier unkeyed text (R-AE47K).

Every `AssistantTextDelta` and `ThoughtDelta` carries that ID, a positive `revision` strictly increasing for that item,
and `replace`. False appends to the item. True replaces the entire item in place in one event, even after intervening
output. An empty replacement withdraws it. A viewer never applies a stale or repeated revision over a newer one.
Revisions need not be consecutive. A bounded transcript can start partway through an item or merge successive appends,
retaining the last revision. After replacement or withdrawal a new attachment must never recover the superseded text.

The supervisor mints each tool call's `id`; the agent's own tool call ID only matches its later messages to the call and
never reaches the stream. Each run mints under a tag no other run of the session uses, and a `/clear` (R-BWGME) does not
restart its count, so no two calls of a session share an `id`, across a `/clear` and a Restart's separator (R-MG4R6),
even when the agent reuses an ended call's ID or a new run's agent numbers its calls as the earlier run did. Lost output
keeps this, with accepted cases. A supervisor can stop before checkpointing output viewers saw, and the host's journal
then drop it (R-G7KCV): every adoption from that checkpoint through the same gap shows the same `id`s, none of them a
lost call's. Each accepted case needs both, from an agent writing more than the journal holds while no supervisor reads
it or the reader lags that far:

- An adoption can give a call the `id` a viewer saw on another call an earlier supervisor of the same run showed but
  never checkpointed; a fold choice kept for that `id` lands on it.
- A call viewers saw before the stop, its start still in the journal, can show under a new `id`, its fold choice reset.

A viewer keys per-call state, such as a fold, by the `id` alone.

A start under the agent ID of a call still running is that call reported again and keeps its `id`; a start under the
agent ID of a call that ended—including a pre-gap running call retired by an output gap (R-2G0T3)—is a new call with a
new `id`. A call's start, updates and finish, and a permission request about it, all carry the same `id`: a request that
comes before its call's start names the `id` that start then joins, and one about a call that already ended names a call
of its own, except that one about a call Farhelm still remembers and counts as ended by itself rather than by the agent
is cancelled (R-2G0T3). Checkpoints keep the minted IDs, their agent IDs and the run's count (R-AE47K).

A question can name the call it belongs to. It then carries the `id` minted for the one call still running in the
current run that the agent's own tool call ID matches without ambiguity, and names no call otherwise. The agent's ID
never reaches the stream with it either.

One exception: calls a supervisor from before checkpoint format 3 wrote. Its transcripts and checkpoints show calls
under the IDs their agent gave them, so those calls can share an `id` with each other, and one whose agent ID is shaped
like a minted one can share it with a call minted after the adoption. A call such a checkpoint left running keeps its
`id` once adopted (R-AE47K, which also states the gaps in that).

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::text_changes_require_a_key_revision_and_operation,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::tool_ids_keep_pass_throughs_apart_from_digests,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::carried_commands_keep_their_own_identity_beside_a_colliding_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_call_started_again_with_its_ending_is_not_cancelled_with_its_turn,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_start_is_the_running_call_again_or_a_new_call_once_it_ended,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_before_its_calls_start_names_the_call_the_start_joins,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::root_approval_joins_the_start_in_either_order,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_after_its_call_ended_names_a_call_of_its_own,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_a_call_farhelm_ended_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::runs_with_their_own_tags_never_share_a_stream_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_never_gives_an_earlier_id_to_a_new_call,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_running_call_adopted_from_format_two_keeps_its_stream_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_call_after_a_gap_never_takes_a_lost_calls_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::after_a_gap_only_a_call_started_since_can_be_asked_about,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::each_run_s_host_starts_with_a_tag_of_its_own,
test:crates/farhelm-supervisor/src/direct_agent.rs::a_fresh_run_tag_is_never_zero_and_never_repeats

### R-119V8: A fresh conversation

`new_conversation` is the user's `/clear`. The message carries no field and says nothing about how a conversation is
started, so each protocol driver in the supervisor decides whether and how its agent can, and refuses the input
otherwise (R-HCKBW).

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::every_input_variant_round_trips,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_is_refused_unless_the_session_is_idle_and_ready,
test:crates/farhelm-proto/src/direct_agent/tests.rs::json_shape_is_pinned

### R-W3HK1: Framing

The helm relays every frame whole and unread, except that it reads an input message's `t` alone (R-QFDQ8). An unknown
field is tolerated; an unknown `t` is not.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::json_shape_is_pinned,
test:crates/farhelm-proto/src/direct_agent/tests.rs::unknown_fields_are_tolerated

### R-6A50T: The catch-up snapshot

The bounded permission offer belongs to this attachment. Omit authority rather than trim away ambiguity. Never replay
permission changes or their request-specific refusals as conversation history.

The snapshot identifies the run across reattachments and distinguishes a replacement even without transcript history.
The run is the same value a direct Error carries as its failed run (R-399SH), or `unknown` when the supervisor cannot
name it, which a receiver never takes for the same run as anything, another `unknown` included. Input sent on an
attachment reaches only the run its snapshot named: the supervisor ends an attachment whose runtime re-adopts a host or
is replaced, so a viewer that matched the run at attach need not check it again for each send. It holds the session's
phase (R-MG4R6), the advertised modes and choices, the plan, the turn in progress, every pending permission request with
its exact current action independent of the retained transcript, withholding approval if an older checkpoint cannot
establish it (title alone, answered only as a refusal: R-2G0T3) and leaving out a restored request whose choices are
unusable until it is cancelled (R-2G0T3), every question still waiting, whole and independent of the retained transcript
(`pending_questions`, including nonblocking forms and each form's actions and consent requirements), the prompts the
supervisor still holds, the change it waits for between turns (`pending`), and the most recent transcript that fits —
pinning a bounded prefix of the current run's checkout-preparation notices still in the supervisor's transcript (its
trim can drop them, R-PS4ZX) ahead of the newest suffix while the phase is starting or failed — with `earlier_omitted`
set whenever events were dropped before or between. The pinned notices come after the last Restart separator, so none
the snapshot keeps follows them. It holds these within the output bound (R-7KWMV); what gives way first is the
supervisor's (R-ZE9PQ). The phase is required: a viewer has no safe default for it. Refuse a transcript containing a
snapshot, `PhaseChanged`, `QueueUpdated`, `UnreadUpdated`, `PendingChanged`, `TurnUncertain`, `QuestionRequested`,
`SubagentsUpdated`, `PromptRefused`, `QuestionResponseRefused`, `ClearRefused`, `CompactRefused`, `Prompts`,
`PromptsSaved` or a notice of the kind `InputRefused`. The first seven live messages change state the snapshot already
supplies, a refusal answers one viewer's input, and prompt settlement belongs to the current attachment. Refuse a
transcript metadata update that carries a Compact operation. Replaying it could revive a wait or attribute a stale
outcome to the current conversation.

The snapshot's metadata supplies the current run's Compact capability, operation and context reading (including the
source of any estimate) on the same terms as a live update (R-MG4R6). Keep the outcome until the next accepted Compact,
ordinary turn or reset so the initiating viewer can recognize it after a reconnect. Absence clears any prior reading or
operation, regardless of transcript history.

The snapshot's `subagents` gives the roster as of attach (R-MG4R6), subject to the snapshot budget (R-ZE9PQ). Absence
clears the roster. Each live `SubagentsUpdated` replaces it whole, counts included.

The snapshot's `conversation` counts the clears that opened a conversation in this run. The required `unexpected_reset`
says that the latest conversation opened independently of the requested clear. Keep that fact through setup and
reattachment so a viewer cannot send held messages to an unrelated conversation (R-A70GF). A pending clear says whether
the run has switched to the new conversation (`named`). Only then can a viewer safely send a prompt for it. The viewer
learns of the opening from a fresh snapshot. A live `PendingChanged` never announces the opening. It can carry
`named: true` for a later setup step of a clear that the snapshot already showed as named.

`ActiveTurn.started_at_ms` always carries the required `TurnStarted.started_at_ms` across checkpoints and adoptions. A
viewer uses it to distinguish a Restart's turn from an earlier run's turn of the same number (R-W4Y0S).
`ActiveTurn.uncertain` records lost continuity even when no gap remains in the transcript. Attached viewers learn of the
loss live via `TurnUncertain`. Trimming alone leaves continuity intact.

Keep known times from checkpoints of format 5 or later. Clear older turn finishes because earlier supervisors could date
them at reconnect. Neither `session/load` history nor the uncheckpointed journal tail gets new timestamps, even on a
deferred read. A prompt starting a turn during catch-up still starts a live turn. A request's time accompanies it in
`PermissionRequested` and survives in `pending_permissions` across checkpoints and reattachments when space permits. It
is absent for requests recovered from the tail or older formats. Omit times across the list before displacing an exact
request at the pending list's byte limit (sum of individual object sizes, R-2G0T3).

A phase change is live only. It tells a viewer that the phase changed since the snapshot or the change before it; in a
transcript, replayed after the snapshot's own phase, it would set a stale one. A snapshot whose transcript holds one is
refused as one nesting a snapshot is.

Each held prompt carries its prompt ID (R-QEZRK), which a viewer quotes to take it back. Every change to the held
prompts after the snapshot comes live as a queue update holding the whole list, which replaces the viewer's copy. One
that took a prompt back at a viewer's request names its prompt ID in `retracted`, so that viewer can return the prompt
to its editor. A queue update is live only, like a phase change. In a transcript it would put back prompts that have
since left, and a snapshot whose transcript holds one is refused the same way.

Each listed prompt says what it waits for and since when, if known. The unread list names prompts that have a row but no
sign of a read: every one given to an agent that reports reads, and otherwise only one that split an open turn. Each has
the time its wait counts from, if known (R-3WY57), and whether the agent reports reads at all. It is replaced whole and
is live only, like the queue. Refuse it in a transcript.

ACP and Claude (Farhelm) send `UserPrompt` immediately before `TurnStarted`. For Claude this records dispatch. Only
matching root input evidence establishes pickup (R-650Q4). Codex sends `TurnStarted` at dispatch so the viewer has a
Stop target. It sends `UserPrompt` inside the turn only once the start is accepted (reply or matching message ID). An
agent can start a turn on its own, with `TurnStarted` alone. Codex announces a start before acceptance and echoes the
prompt only on acceptance. Prompts that waited together open one turn (R-ACCKR). Their `UserPrompt`s follow one another
with nothing between, right before that one `TurnStarted`, or for Codex inside the turn. A steer names the observed turn
in `SendPrompt.steer_turn` and can join only that turn. A steer gets a `UserPrompt` on a root `userMessage` with its
exact `clientId` in the expected turn (R-ACCKR). Between its accepted reply and that item the listing holds it, marked
as waiting for the current step. Neither starts a turn or resets its clock. A held prompt leaves the held list by a
queue update before any echo, and one taken back leaves by a queue update alone. A held prompt and its `UserPrompt`
carry the same ID. A live-only refusal names the prompt to its sender.

The snapshot, prompt record and list of undelivered prompts come from the same instant (R-ZE9PQ). The record and list
follow in one or more `Prompts` messages before `ReplayComplete` and any live event. Each carries the same record ID
(`ledger`) and total number of prompts accepted (`accepted`). Together they list every open prompt and the last 64
settled ones by acceptance order, with state, evidence of a read and whether saved (R-ACCKR). Even an empty record ends
with a message marked `last`. Until then the viewer settles nothing. After a reconnect it settles sends from that record
by ID alone (R-A70GF). A transcript may have lost the row or replayed the same text for a different prompt.

The record's `turn` names the open turn a prompt started or joined. A write alone leaves a Codex start or steer `sent`
without proof of a read. If a steer's turn ends before dispatch or the agent rejects a start or steer, the sender can
recover it from its outbox even after missing the live refusal. Its record entry says `refused`. If the sending
attachment was already gone at refusal, the entry says `undelivered` and the host lists it instead (R-ACCKR). Losing the
answer after a write does not prove refusal.

The `undelivered` list in those messages carries the prompts the agent did not get or may not have got, oldest first.
Each names its prompt, says whether delivery is uncertain and where the text belongs under Up (R-F8PMQ). Missing text
means the supervisor could not keep it whole. Empty text means a prompt with files alone. When even the attachment paths
would not fit, the supervisor sends their count in `missing_files` so the viewer can still count any files it cannot
restore. Otherwise it sends the paths and omits the count (zero), as in the checkpoint. Each later `Prompts` message
adds to that list, with `last` set and no record entries. A viewer applies additions in order, dropping the oldest past
either bound (R-7KWMV). A fresh attachment replaces the list, including after a successful `/clear`.

A `session/load` replay (R-TK73X) carries the conversation's earlier prompts as `UserPrompt` events too, with no
`TurnStarted` after them, and runs only while the phase is starting. No prompt goes to the agent before it is ready
(R-MG4R6), but the step that makes it ready can send some (a launch's initial prompt, and prompts held while it
started), and the move to ready is told after that step's own events (R-ZE9PQ). On ACP each such prompt and its
`TurnStarted` come while the phase still reads starting, and a prompt sent in any later step comes after the move to
ready. A viewer recognizes a live prompt sent during startup by its ID (R-QEZRK), so a stop need not wait for
`TurnStarted`. A load's replay has no prompt ID.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::a_listed_prompts_wait_is_pinned,
test:crates/farhelm-proto/src/direct_agent/tests.rs::the_unread_list_is_bounded_distinct_and_live_only,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::startup_notices_trim_oldest_first,
test:crates/farhelm-proto/src/direct_agent/tests.rs::compact_state_and_context_travel_together,
test:crates/farhelm-proto/src/direct_agent/tests.rs::compact_operations_and_refusals_stay_out_of_history,
test:crates/farhelm-supervisor/src/direct_agent/claude/input.rs::merged_inputs_survive_adoption,
test:crates/farhelm-proto/src/direct_agent/tests.rs::snapshot_transcript_refuses_a_clear_refusal,
test:crates/farhelm-proto/src/direct_agent/tests.rs::subagents_are_bounded_live_state,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::rejected_queued_start_keeps_its_files_until_refusal,
test:crates/farhelm-proto/src/direct_agent/tests.rs::the_record_names_an_accepted_steers_turn_and_keeps_refusals,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::saved_choices_wait_for_catch_up_and_room_before_releasing_prompts,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unusable_saved_request_is_cancelled_before_the_first_snapshot,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_clear_names_the_conversation_boundary,
test:crates/farhelm-proto/src/direct_agent/tests.rs::prompt_settlement_is_outside_the_transcript,
test:crates/farhelm-proto/src/direct_agent/tests.rs::live_additions_preserve_the_whole_eviction_order,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_live_undelivered_prompt_arrives_before_its_save,
test:crates/farhelm-proto/src/direct_agent/tests.rs::snapshot_transcript_is_flat_and_bounded,
test:crates/farhelm-proto/src/direct_agent/tests.rs::context_is_additive_in_snapshots_and_live_metadata,
test:crates/farhelm-proto/src/direct_agent/tests.rs::context_is_checked_on_both_metadata_paths,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_six_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retraction_reaches_viewers_once_a_checkpoint_holds_it,
test:crates/farhelm-proto/src/direct_agent/tests.rs::snapshot_transcript_refuses_a_phase_change,
test:crates/farhelm-proto/src/direct_agent/tests.rs::snapshot_transcript_refuses_a_queue_update,
test:crates/farhelm-proto/src/direct_agent/tests.rs::snapshot_transcript_refuses_a_prompt_refusal,
test:crates/farhelm-proto/src/direct_agent/tests.rs::snapshot_transcript_refuses_an_input_refusal,
test:crates/farhelm-proto/src/direct_agent/tests.rs::snapshot_transcript_refuses_live_question_events,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::consequential_forms_require_an_explicit_answer_even_after_reattach,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_queued_prompts_id_is_required_and_a_queue_update_is_bounded,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::every_queue_change_is_one_whole_queue_update_ahead_of_the_echo,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::held_prompts_follow_the_supervisors_queue_updates,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_prompt_with_a_held_prompts_text_leaves_the_held_list_alone,
test:crates/farhelm-proto/src/direct_agent/tests.rs::the_phase_is_pinned_and_required,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_loads_replayed_prompts_come_while_starting_and_the_launch_turn_before_ready,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_replayed_prompt_does_not_settle_a_held_prompt_with_its_text,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_launch_turn_before_ready_is_a_turn_of_this_run,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_loads_replay_leaves_the_activity_line_ready,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_starting_or_failed_snapshot_puts_the_runs_startup_notices_ahead,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_long_replay_keeps_the_runs_startup_notices_in_a_failed_snapshot,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_user_message_chunk_is_a_prompt_only_while_a_load_replays,
test:crates/farhelm-proto/src/direct_agent/tests.rs::the_snapshot_run_is_pinned_and_required,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_snapshot_names_its_run_through_reattaches_and_a_new_one_after_restart,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_permission_requests_action_is_pinned_and_bounded

### R-Q6JN1: A prompt's recordings

For agents that accept recordings, the list travels on the send input, the held prompt and the `UserPrompt`. The
supervisor stores and returns it unchanged and acts on nothing in it. A prompt from another agent, a launch's initial
prompt and a `session/load` replay have none. A viewer draws from the list alone and never infers a recording from a
file name or matching text.

Each entry names one of the prompt's attachments, each at most once. The length is in milliseconds, at most 600,000. The
range is absent when no intact instruction is in the text. Otherwise it is nonempty, falls on character boundaries
inside the text and overlaps no other entry's. A message that breaks this is refused (R-77XBE). Cutting a prompt's text
to fit drops its list. Omit an empty list, so a prompt without recordings encodes as it did before. The list counts
toward the prompt bound and the queue's measure (R-7KWMV).

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::prompt_recordings_round_trip,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::recordings_are_refused_before_dispatch_or_queueing,
test:crates/farhelm-proto/src/direct_agent/tests.rs::malformed_recordings_are_refused,
test:crates/farhelm-proto/src/direct_agent/tests.rs::recordings_count_toward_the_prompt_bound,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::recordings_reach_the_queue_and_echo_but_never_the_agent,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_queue_entry_measures_as_the_protocol_measures_it,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::cutting_a_prompt_drops_even_recordings_in_the_kept_prefix,
test:crates/farhelm/tests/e2e/direct_agents.rs::queued_prompts_outlive_their_viewer_and_a_supervisor_restart, review

### R-QEZRK: A prompt's ID

On a fresh create the supervisor uses `initial-` followed by the prompt record's ledger ID. The desktop needs that
identity to recognize the first message even when the stream opens before the create reply.

The ID is required on the send input and on every held prompt, unique across apps and sends and bounded like every
identifier (R-77XBE). It is absent on `session/load` history and on transcript rows saved without one. For a waiting
prompt saved without one the supervisor derives an ID (R-AE47K) and includes it in the queue listing and echo. The ID
stays the same through supervisor restarts. The duplicate check covers the prompt record and the undelivered list,
including a list kept until a clear is saved (R-ACCKR). Nothing is resent (R-PXT0D).

enforced_by:
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_prompt_id_is_required_on_a_send_and_bounded_everywhere,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_held_prompt_is_measured_as_the_checkpoint_encodes_it,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_prompts_id_reaches_the_queue_and_echo_but_never_the_agent,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::only_replayed_prompts_carry_no_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_queue_entry_measures_as_the_protocol_measures_it,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::cutting_a_prompt_keeps_its_id,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::a_refused_prompt_is_named_and_other_refused_input_is_a_notice,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_prompt_is_delivered_to_a_direct_agent_and_its_status_is_listed,
test:crates/farhelm/tests/e2e/direct_agents.rs::queued_prompts_outlive_their_viewer_and_a_supervisor_restart

### R-BGGMT: How a diff is drawn

`ToolBody::Patch` carries one file's patch as supplied, with the path, the operation (add, delete or update, including
the destination of a move), and whether it is proposed, applied or failed. Show that patch directly. Never infer an old
or new file from a unified diff. A permission request must carry the complete proposed patch. Never substitute the
transcript's copy, which may have been shortened or superseded. Display counts (`patch_line_counts`) count every line
supplied for an add or delete on the corresponding side. For an update count lines starting with `+` or `-` after the
first `@@` hunk header, so file headers don't count. These counts describe the patch even if the edit failed. A
shortened patch in a tool event takes the same `truncated` mark and contributes to the whole edit's totals before
shortening, as a diff does.

A viewer draws a `ToolBody::Diff` as its changed lines alone: those between the lines its old and new text share at the
start and at the end (`diff_common_lines`); a new file (no `old_text`) is all added lines. The supervisor sends a
permission request's diff without the lines around its change that are identical to the byte, line breaks included
(`diff_as_drawn`), so a small edit to a large file fits the pending budget: every line that differs in any byte stays,
as the agent wrote it. It keeps the identical lines the viewer's comparison needs to draw what the whole texts would
draw, and one beside a pure insertion or deletion; a new file is sent whole. A diff in a tool call's own events is
reduced the same way first.

If the call is still too long for its event (R-PS4ZX), the supervisor keeps the first changed lines of each side of a
diff and leaves out the later ones, never the identical line beside a pure insertion or deletion. Mark each diff that
loses changed text `truncated`. Room that one part of the call, or one side of a diff, doesn't need goes to those that
do, whatever their order. Cutting never makes a line outside the changed region look like a change. Only a side's first
changed line is ever cut inside, when it is too long by itself or when the other side's is, with a marker for each end
left out. When both sides have changed lines, both excerpts start at the same place, at the start of the line or shortly
before the first difference. In a call that is too long, a long identical line kept beside an insertion or deletion is
cut too, in any of its diffs and the same on both sides, so that it is still not drawn. That alone doesn't make the diff
`truncated`, since no change is missing.

A call with a `truncated` diff or with parts left out (`omitted_parts`) carries `diff_totals`, the added and removed
lines of all its diffs before any cut. Count them as a viewer counts a whole diff (`diff_line_counts`, where an empty
text has no lines). The totals are absent when the call lost nothing, when it has no diff or when the supervisor can't
know that it has the whole content, as with a call from an older checkpoint. Such a call's body can end with the text
`CUT_DIFF_TEXT`, which earlier supervisors wrote instead of the mark. Viewers recognize those calls by that text, so it
never changes. When the room is too small for the markers and the difference, two first lines that are cut inside can
come out the same, and then no change is drawn and only the mark tells of it (accepted gap).

The reduction serves two ways of comparing lines, and which a viewer uses is its own behavior, not this rule: as
written, line breaks included, as the desktop compares them, so a change of only a tab against spaces, a line ending or
the final line break draws as a changed line; and as laid out (`layout_lines`), drawing such a change as none. The
request carries such a change either way. A viewer comparing lines any other way may need lines the reduction drops, so
adopting one changes the reduction with it. Drawing more of a diff (context, line numbers) would make the ask bar show
less than the agent asked about. A supervisor and a desktop of other builds meet at one protocol version (R-AF6SM), so
changing the drawing, the counting or the reduction bumps the protocol (R-BHMV9), unless every desktop build at that
version still draws and counts the whole texts' changed lines from either build's reduction.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::a_diff_reduced_to_what_is_drawn_draws_the_same,
test:crates/farhelm-proto/src/direct_agent/tests.rs::file_changes_keep_the_patch_and_its_status,
test:crates/farhelm-proto/src/direct_agent/tests.rs::diff_line_counts_match_the_reduction,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_small_edit_to_a_large_file_reduces_to_the_changed_lines,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_change_only_in_layout_stays_in_the_reduced_diff,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::the_ask_bar_draws_a_reduced_diff_as_the_whole_one,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_diff_shows_changes_only_in_layout_and_counts_an_empty_file_as_no_lines,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_small_edit_to_a_large_file_is_asked_about_and_a_large_one_is_not,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_small_edit_to_a_large_file_shows_only_its_own_lines,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_cut_call_keeps_its_totals_through_the_event_bound,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::unused_room_goes_to_long_parts_in_any_order,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::long_replacements_start_together_near_the_first_difference,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::only_a_restore_recognizes_the_old_part_count,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_cut_sentence_stays_last,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_drawer_counts_parts_that_only_the_request_keeps,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_tool_event_fits_the_bound_whole_paths_and_escaping_included,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_full_body_of_cut_diffs_is_fitted_valid,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_change_too_long_to_show_keeps_its_first_lines_and_says_so,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::an_enormous_line_is_cut_without_moving_the_change, review

### R-77XBE: Hardened decode

Require the Compact target and request ID even in the initial conversation. Check the ID in both directions (R-MG4R6).
Reject an unknown run on the input, an unknown status or source, and any context reading alongside a running operation
on either metadata path.

Reply and thought item IDs obey the same bounds as tool IDs. Their revisions are positive unsigned 64-bit numbers. Both
a patch's path and its optional move destination obey the diff path bounds. Only whole proposed patches may appear in
permission requests, including in a snapshot.

Reject a `steer_turn` alongside `intent: "queue"`. Whether a target is still steerable is the supervisor's decision. An
unverified selection needs a nonempty model ID and may include an effort ID. Both IDs and pending configuration values
have the same bounds as current values.

On attach and live, each pinned child's key is a positive unsigned 64-bit number unique within the roster. Both its
label and any assignment obey the label bound (4096 bytes).

A permission request offers at least one option, and none of its diffs is marked `truncated`. What the user approves is
never shortened (R-2G0T3). A tool call update or finish without a body carries neither `diff_totals` nor a nonzero
`omitted_parts`, which describe a body. Free text (prompts, replies, diffs, notices) is bounded by the message size
alone, and is escaped by its renderer, never here (R-TVR0D).

The prompt ledger, each recorded or saved prompt ID and each ID used to place a prompt in recall order are identifiers
too. So is each ID in the unread list, which names a prompt only once. The bounds on the record and undelivered list
apply to individual messages and to the entire catch-up (R-7KWMV). An undelivered prompt's attachment paths obey R-MQ6EB
even when the supervisor no longer has the text. A nonzero `missing_files` requires absent text and an empty path list
and cannot exceed the same 32 files.

A question has at least one field, and a choice at least one option, all within the shared counts (R-7KWMV). Its
`request_id`, a response's `submission_id` and every field and option handle are identifiers, and handles are unique
within their list, as is each field a response answers. The handles are the supervisor's: a response names a field and
an option by them, never by the names and values the agent used. Those identify nothing on the stream, and one appears
there only as the visible title or label of a field or option the agent gave no other. Answers travel as a list of field
and typed value, so a field answered twice is refused instead of one answer silently replacing the other. A decline or
cancel carries no answers. A consequential form has only required single choices or text fields, all without defaults.
Each resolved answer has its field's type. A choice's default and a resolved question's selections name only options
their field offers, none twice. A single choice with `other: true` also accepts text in place of a selection. Without it
the field accepts only a selection, even if another field is called Other. Decoding stops there: whether an answer meets
the form's constraints is not a malformed message but the user's to correct (R-7KWMV's shared check).

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::the_unread_list_is_bounded_distinct_and_live_only,
test:crates/farhelm-proto/src/direct_agent/tests.rs::malformed_messages_are_refused,
test:crates/farhelm-proto/src/direct_agent/tests.rs::compact_requires_a_known_target,
test:crates/farhelm-proto/src/direct_agent/tests.rs::compact_id_is_bounded_everywhere,
test:crates/farhelm-proto/src/direct_agent/tests.rs::compact_state_and_context_travel_together,
test:crates/farhelm-proto/src/direct_agent/tests.rs::subagents_are_bounded_live_state,
test:crates/farhelm-proto/src/direct_agent/tests.rs::text_changes_require_a_key_revision_and_operation,
test:crates/farhelm-proto/src/direct_agent/tests.rs::approval_requires_a_complete_proposed_patch,
test:crates/farhelm-proto/src/direct_agent/tests.rs::queue_and_steer_are_mutually_exclusive,
test:crates/farhelm-proto/src/direct_agent/tests.rs::pending_choices_have_the_same_bounds_as_current_choices,
test:crates/farhelm-proto/src/direct_agent/tests.rs::unverified_ids_have_the_same_bounds_as_choices,
test:crates/farhelm-proto/src/direct_agent/tests.rs::permission_requests_reject_shortened_diffs,
test:crates/farhelm-proto/src/direct_agent/tests.rs::bodyless_events_reject_diff_totals_and_omitted_parts,
test:crates/farhelm-proto/src/direct_agent/tests.rs::prompt_updates_obey_the_same_bounds_as_catch_up,
test:crates/farhelm-proto/src/direct_agent/tests.rs::missing_files_replace_the_paths_of_an_undelivered_prompt,
test:crates/farhelm-proto/src/direct_agent/tests.rs::identifiers_are_bounded,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_prompt_id_is_required_on_a_send_and_bounded_everywhere,
test:crates/farhelm-proto/src/direct_agent/tests.rs::permission_options_are_bounded,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::a_malformed_form_is_refused,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::consequential_forms_require_an_explicit_answer_even_after_reattach,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::custom_text_replaces_one_listed_option,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::a_malformed_response_is_refused,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::a_resolved_question_is_self_consistent,
test:crates/farhelm-proto/src/direct_agent/tests.rs::output_size_is_bounded

### R-7KWMV: Size bounds

The prompt bound is measured on the encoded message, since escaping can multiply a prompt's length; the composer checks
it before sending, so a prompt it accepted never ends the attachment at the helm's frame bound. The supervisor enforces
the same bound on decode.

The supervisor's prompt-queue bounds (R-ACCKR: `DIRECT_AGENT_MAX_QUEUED_PROMPTS`,
`DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES`, each prompt measured by `queued_prompt_bytes_with_intent`, the length of its
checkpoint queue entry including a non-default intent or a steer target) live here too, so the composer refuses a prompt
the queue would refuse before it clears the editor, while the supervisor's refusal stays the authority. A listed steer
that Codex accepted counts like any other. The unread list names at most 80 prompts (the 64 unread at which new ones are
refused and the 16 the queue can still release), so it fits whole in one message. A supervisor and a desktop of other
builds meet at one protocol version (R-AF6SM), so changing a bound or the measure bumps the protocol (R-BHMV9).

Each listed prompt carries its share of the queue bound in bytes (`checkpoint_bytes`, 1 through 131072). The viewer
counts that value. When an older checkpoint omitted or repeated an ID, the replacement lives in the prompt record and
the restored queue slot is measured without an ID.

The viewer relies on the record keeping the 64 settled prompts accepted last. In addition it can have up to 4,096 open
prompts restored from an older checkpoint's outstanding writes plus the 16 in the queue (R-ACCKR). So the record and a
save notice each name at most 4,176 prompts. A record too large for one output message splits only between entries. It
fits beside the snapshot within the 16 MiB attachment bound (R-4DZA6).

The `undelivered` list holds at most 128 entries and 1 MiB of JSON, including paths, escapes, brackets and commas
(`undelivered_bytes`). Each entry must fit in a message with its envelope. Live additions may span several messages when
one ending displaces older entries, even entries added at that same ending. Each message fits both bounds.

The roster holds at most three rows on attach and in each live update. Both counts are unsigned 32-bit numbers.

The bounds on questions live here for the same reason, and changing one bumps the protocol too. At most 8 wait at once,
blocking and nonblocking together, with at most 32 fields each and 64 options for a choice, and together they encode to
at most 64 KiB (`question_bytes`). A response has the prompt's bound for the prompt's reason. The desktop and the
supervisor judge an answer against its field by one shared check. It refuses blank text in place of a listed option
(R-77XBE). Changing what the check accepts bumps the protocol as well. The largest question and its largest response fit
together in one event a transcript keeps whole (R-PS4ZX).

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::the_unread_list_is_bounded_distinct_and_live_only,
test:crates/farhelm-proto/src/direct_agent/tests.rs::prompt_bound_is_below_the_frame_ceiling,
test:crates/farhelm-proto/src/direct_agent/tests.rs::subagents_are_bounded_live_state,
test:crates/farhelm-proto/src/direct_agent/tests.rs::prompt_catch_up_fits_whole_entries_in_bounded_frames,
test:crates/farhelm-proto/src/direct_agent/tests.rs::live_additions_preserve_the_whole_eviction_order,
test:crates/farhelm-proto/src/direct_agent/tests.rs::decode_holds_prompts_to_their_bound,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::pending_questions_are_bounded_together,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::a_response_is_held_below_the_frame_ceiling,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::a_submission_is_judged_as_a_whole,
test:crates/farhelm-proto/src/direct_agent/question/tests.rs::custom_text_replaces_one_listed_option,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::the_largest_answered_question_is_kept_whole,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_held_prompt_is_measured_as_the_checkpoint_encodes_it,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_queue_entry_measures_as_the_protocol_measures_it

### R-MQ6EB: Attachments

Decoding checks only the shape the summary states. For Codex (Farhelm) the supervisor also verifies a path against this
session's completed uploads before handing it to the agent. A well-formed path alone cannot authorize use as a local
image or audio file. For ACP and Claude (Farhelm) the supervisor trusts the owning helm to supply upload paths
(R-BN9KY). For Claude, append each path separately to the prompt as a quoted string. This gives Claude the name of the
file on the session host. Whether Claude can read it depends on its access there.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::attachments_are_host_paths,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::recordings_are_refused_before_dispatch_or_queueing,
test:crates/farhelm-supervisor/src/direct_agent/claude/input.rs::merged_inputs_survive_adoption, review
