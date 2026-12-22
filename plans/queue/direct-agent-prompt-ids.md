# Tell a direct agent's prompts apart by an ID

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended, inside a checkout of `scode/farhelm`.

## Goal

When you send a prompt to a directly integrated agent (Antigravity (ACP) today), the app learns what became of it by
looking for its words in what the host says back. That goes wrong when two prompts read the same, and a refusal names no
prompt at all. So a prompt lost with the connection can look delivered because you once sent the same text, and a
refused prompt can sit on `sending…` until the app reconnects. After this work every prompt sent from the app carries an
ID, and the host's answers and history name it.

Acceptance criteria:

- A prompt the host refuses stops showing `sending…` at once. It comes back into the editor if that is empty, or is
  named beside the draft, with the host's reason in the transcript, as a refused prompt already does when a later one
  goes through. When several are refused while the agent still takes prompts, the note accounts for every one of them,
  also when the draft was cleared in between.
- Refusing a later prompt never hands back an earlier one, which may have run. Only the host's echo of a later prompt,
  or its row in the queue, shows that an earlier unanswered one was refused.
- A prompt lost with the connection is never taken for an earlier one with the same words, or the same files and no
  words.
- Two identical prompts on their way each settle by their own answer, whatever order or outcome.
- A prompt from another window never settles one of yours.
- A prompt still queued on the host is recognised after a reconnect and after a supervisor restart.
- An unrelated warning no longer stops `Sending` for a prompt still on its way.
- Prompts are still never sent twice. Queueing, `/clear`, Escape and Ctrl+C otherwise work as today.
- Sessions already running when Farhelm updates keep running, with their queued prompts.

What stays uncertain: a prompt whose record was trimmed from a long transcript or wiped by `/clear`, as today (such a
prompt comes back into the editor as if it had not been received, so sending it again would run it twice), or is missing
after a Restart, because the agent replayed the conversation or its host was gone. The app can sometimes recognise the
Restart kind by its words today and no longer will. For that kind it says that the agent restarted before confirming the
prompt, and counts any others. A prompt queued before the update has no ID. If the connection drops while you take it
back with Escape, the app names it as unconfirmed, even if it is still queued.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:

  > **Give each prompt to a direct agent an ID.** Answers and history then name the prompt they mean, so a lost prompt
  > can't look delivered and a refused one can't stay on `sending…`. Do this after the two direct agent entries above
  > and before the direct Codex driver. Item 16.

- **The maintainer's decisions**: "Each prompt carries an ID from the app, and the supervisor names it in its answers
  and history. That closes the R-A70GF gaps that come from matching by content. What trimming or `/clear` erased stays
  uncertain." On 2026-12-22 the maintainer also approved what the app says about a prompt it can't account for after a
  Restart, with its rule text and accepted gap (R-A70GF in `### Must change`).
- **Repository rules**: see `## Spec compliance`.
- **Planner's choices**, open to challenge:
  - The ID is a random UUID the app makes when it sends. Prompts on their way live only in the app's memory, so the app
    needs no counter to save and two windows can't collide.
  - No fallback to matching by words. A protocol bump makes one unnecessary (below), and keeping one would keep the bug.
  - A refusal is its own message, not a warning with an optional field. Every other warning would carry a field that
    means nothing.
  - The queue's existing number (`QueuedPrompt.id`, which Escape quotes) stays. It covers prompts with no ID, and it
    changes when the supervisor rebuilds its state, which R-ACCKR relies on.

Background, evidence and rejected alternatives: `lore/2026-12-22-structural-improvement-assessment.md`, item 16. That
file is a dated record. Where it and this file differ, this file wins.

This plan runs after `acp-gap-stale-tool-actions.md` and `direct-agent-host-loss.md` have landed. The first adds
checkpoint format 7 and rewrites the part of R-AE47K this plan extends. The second is the other direct agent work the
maintainer's entry puts before this. `lost-tool-details.md` changes no saved format, so it can land before or after this
plan.

## Out of scope

- Sending a lost prompt again automatically, or having the host drop a repeated ID. Nothing is ever resent (R-PXT0D), so
  there is nothing to deduplicate.
- Replacing the queue's own number, or letting Escape take back a prompt that is still `sending…`.
- Sending the ID to the agent, or matching the agent's replayed history to it. ACP has no field for it.
- A marker for which conversation a transcript shows, which is what telling a `/clear` from another window would need.
- The direct Codex driver and its `clientUserMessageId`. That runs between the supervisor and Codex.
- `runtime.rs`'s `queued_prompts_missing_from`. It only counts lost prompts, and counting by content is right there.
- An existing race on reconnect: the supervisor takes the new snapshot before it removes the previous attachment, so a
  prompt still arriving on the old connection can be accepted in between, after the app was told it wasn't received.
  Correcting that needs the app to remember IDs it already handed back, or a change to how the supervisor attaches.
  Found by reading, not reproduced. Don't fix it here.
- Counting the prompts dropped when the agent ends. That note names only the first, as R-A70GF says today.
- These queue items, which IDs don't fix: `trailing-bind-run-clears-retracting-on-replacement.md`,
  `trailing-retracting-missing-before-clear.md`, `trailing-multiple-before-clear-in-flight-dropped.md` and
  `trailing-output-gap-does-not-end-sending.md`.

## Implementation outline

**Older hosts and apps.** The hello refuses any other protocol version outright (R-AF6SM), so a new app never talks to
an old supervisor or the reverse: the host shows as needing an update until it is updated. The app relies on the ID
being returned, so this is a protocol bump even where a field would decode without one (R-BHMV9). Agent hosts are
separate: they carry the supervisor's checkpoint without reading it, so running agents survive the update.

**Wire (`crates/farhelm-proto/src/direct_agent.rs`).**

| Where                                  | Field                               | Absent when                                                                     |
| -------------------------------------- | ----------------------------------- | ------------------------------------------------------------------------------- |
| `DirectAgentInput::SendPrompt`         | `prompt_id: String`, required       | never                                                                           |
| `DirectAgentOutput::UserPrompt`        | `prompt_id: Option<String>`         | a launch's first prompt, replayed history, a transcript saved by an older build |
| `QueuedPrompt`                         | `prompt_id: Option<String>`         | a prompt queued by an older build                                               |
| new `DirectAgentOutput::PromptRefused` | `prompt_id: String`, `text: String` |                                                                                 |

Check each ID with `check_id`. `PromptRefused` is live only and goes to the one viewer that sent the prompt: refuse it
inside a snapshot's transcript, as `QueueUpdated` is, and keep it out of the supervisor's. Count the ID in
`queued_prompt_bytes`, so the app and the supervisor still measure a queued prompt alike. Bump `PROTOCOL_VERSION` to the
next free number and rename its pin test.

**Supervisor.**

- `acp.rs`: carry the ID through `on_input`, the driver's `QueuedPrompt`, `queue_listing`, `send_queued` and
  `send_prompt` to the `UserPrompt` event. Never put it in an ACP message. The launch prompt and the
  `user_message_chunk` replay give `None`. A prompt from another agent (`service/core.rs`, dormant) makes its own UUID.
- Wherever the crate or its tests build a `SendPrompt`, give it an ID, `prompt()` in
  `crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs` included. That live test isn't run here, so only the
  all-targets build checks it.
- `transcript.rs`: `fit_event` rebuilds a `UserPrompt` whose text it cuts, so carry the ID across.
- `service/direct_stream.rs`: `DirectInput::send` takes the ID from a `SendPrompt` before handing it on. The refusal
  channel carries the reason and that ID, and the sender turns it into `PromptRefused`, or into today's `Notice` for any
  other input. The backlog bound stays (R-1RGP7).
- `checkpoint.rs`: the ID on a waiting prompt is a new optional field of a frozen, strict type. Look at the newest
  format the code writes. Fetch the tags. If no release tag (stable, RC or dev) has that format's fixture directory
  (`crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v<N>/`) in its tree, extend that format in place,
  with the field optional and a further golden blob. Ancestry isn't enough, since a release can hold the format as a
  cherry-pick. Format 3 was extended in place before its release too (HISTORY, 2026-12-12), but its mid-turn golden was
  regenerated then; don't do that here. The test that compares this build's output with that format's goldens will
  differ on every scenario with a waiting prompt, since each now has an ID. For the goldens written before the ID,
  remove the ID from the written side's waiting prompts before comparing, and say why in the test. Compare the new
  golden whole. Otherwise add the next format with its own golden set. So format 7, from
  `acp-gap-stale-tool-actions.md`, is extended while it is unreleased, and followed by 8 once it is released. Make this
  check again just before delivering, and say in PR 1's description that the landing must repeat it after its rebase: if
  a release tag's tree has that directory by then, the ID needs the next format number instead. Never regenerate a
  golden. `state_fits_format` refuses the field under older headers, in both of serde's encodings, as it does for
  recordings (the ID is the fourth field of `QueuedPrompt`).
- In a saved transcript the ID needs no code of its own. Every ID is checked when it arrives, so a bad one means a
  damaged checkpoint, and `restore_events` already turns an event it can't read or validate into one notice and keeps
  the rest. On a waiting prompt a bad ID makes the checkpoint unreadable, as bad recordings do.

**App (`crates/gui/farhelm-gui/src/direct_agent/`).** `InFlight` gets the ID that `send_prompt` makes, and
`transcript.rs`'s `Item::Prompt` keeps the one it was given. The crate needs the workspace's `uuid`
(`uuid.workspace = true`).

| Event                                                     | What the app does                                                                                                                                                                                                                                                                                                                                                     |
| --------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `UserPrompt` or a newly queued prompt with one of our IDs | That prompt has arrived: remove it from `in_flight`, also while the agent is starting. Earlier prompts of ours on the same attachment still unanswered were refused and are handed back, as now.                                                                                                                                                                      |
| The same with another ID or none                          | Settles nothing.                                                                                                                                                                                                                                                                                                                                                      |
| `PromptRefused` with one of our IDs                       | Draw the reason as a warning and hand back that prompt alone (`HandedBack::Refused`). Earlier ones stay `sending…`: a refusal can overtake an earlier prompt's echo (R-HCKBW), so that one may have run.                                                                                                                                                              |
| `PromptRefused` for a prompt already handed back          | Draw the reason only.                                                                                                                                                                                                                                                                                                                                                 |
| A reconnect to the same run                               | A cut-off prompt whose ID is in the queue or anywhere in the transcript arrived. The rest are handed back, or marked uncertain after `/clear`, as now.                                                                                                                                                                                                                |
| A reconnect to a replacement run                          | The same check. None of the rest goes to the editor. One sent before a dispatched `/clear` keeps its uncertainty note, as now. For the others, the note names the first in the new words (see R-A70GF below) and counts the rest. A prompt that was only waiting to be put back in the editor is named first instead, in today's words, and the note counts the rest. |
| A cut-off take-back (Escape)                              | ID in the queue: it never went, nothing to do. ID in the transcript: it went, nothing to restore. In neither, with the whole transcript shown: back into the editor. In neither, with earlier rows trimmed: named as uncertain. No ID: always named as uncertain, even if the queue lists it.                                                                         |

Prompts come back one at a time, with draws between them, and `put_back` replaces the note each time. When a prompt is
handed back for any reason (refused, cut off or taken back), or `settle_stale` names a take-back that may have gone,
while a note about other handed-back prompts is still up (`Unsent::Restored`, `Named`, `Others` or `Replaced`), keep
those prompts counted. If it goes to the prompt history, add it to that note's count (`More`). If it goes into the
editor, its own note carries the earlier note's history prompts in its count, a named one included. `Named.files` is the
total for its prompt and the others, so raise it along with `more`. So when a `Named` note is folded into another note's
`More`, take its `files` once, not `files` plus `more.files`.

`bind_run` uses one note, `Unsent::Replaced`, for both a prompt cut off by the reattach and one still waiting to be put
back (`self.restore`). They now need different words, so it has to know which it holds. It also names only the first and
forgets the rest, `self.restore`'s own count included. Give `Unsent::Replaced` the `More` count that `Named` has and the
same words for it (without the Up hint where the closed line replaces the editor, as `Others` does). Push the dropped
prompts, the named one included, to the prompt history (`self.cleared`) as `Named` does, so that the count's words are
true, and carry over the history prompts of a note it replaces. This needs no other state: both the count and the
history exist.

Keep the order rule: an earlier unanswered prompt was refused once the supervisor echoes or queues a later one. A later
one's refusal never triggers it. Its only purpose now is a refusal dropped past the backlog bound: without it that
prompt would show `sending…` even after later ones went through. Delete what content matching needed:
`expected_dispatch` and its handling, `reached_the_supervisor`'s comparison, `settle_cut_off`'s newest-N multiset, and
`sent_prompts` and `last_prompt` where nothing else reads them. `InFlight::warned` now follows only
`NoticeKind::OutputLost`. Rewrite the module doc's "Prompts and the queue" and activity line paragraphs, and every other
comment that says a refusal names no prompt or that answers are matched by content, citing R-A70GF rather than restating
it:

- in `view.rs` (PR 2), the docs of `REFUSED_TEXT`, `InFlight`, `Retracting::stale`, `HandedBack::Refused`,
  `settle_in_flight`, `queue_updated`, `settle_stale`, `queue_would_refuse`, `waiting_target` and `cancel_turn`, and the
  notice arm in `output`;
- the "Input" section of `service/direct_stream.rs`, and the docs of `queued_prompt_bytes` and `DirectAgentOutput` in
  the protocol crate (PR 1).

## Expected complexity

- **Extends**: the existing send, queue, echo and refusal messages; the versioned checkpoint; the app's `in_flight`
  settling.
- **Adds**: one ID field in four places, one stream message, one protocol version, and one checkpoint field with its
  goldens. The restart note gains the count other notes have. No new service, store, timer or acknowledgement.
- **Touches**: `farhelm-proto`'s `direct_agent.rs`; the supervisor's `acp.rs`, `transcript.rs`, `checkpoint.rs`,
  `direct_stream.rs` and one line of `core.rs`; the app's direct agent `view.rs` and `transcript.rs` and its
  `Cargo.toml`; fakes and tests that build these messages, one live drift case included. Spec text in six contract
  files, with one new rule.
- **Most likely to grow**: mechanical test edits, since many tests build `UserPrompt` and `SendPrompt`. The app's
  settling code should get smaller.

It has become more complex than expected if it needs any of these: matching by words kept beside the ID; an ID the host
has to remember after the prompt leaves the queue and transcript; an acknowledgement message; a tolerant reader for bad
IDs in transcripts; saving `in_flight` on disk; a change to the agent host's protocol or the helm's handling beyond the
`t` it reads; a second ID type; or a new state for prompts of "maybe" fate.

## PRs

1. `plan/direct-agent-prompt-ids/01-prompt-ids-on-the-wire` — `refactor!: name each direct agent prompt by an ID`. Wire,
   supervisor, checkpoint, protocol bump. The app sends an ID and still settles as before. It draws `PromptRefused` as
   today's warning, which also ends `Sending` as a warning does (`InFlight::warned`, set only for `Notice` now).
   - Proto tests: extend `json_shape_is_pinned` and `every_output_variant_round_trips`;
     `a_prompt_id_is_required_on_a_send_and_bounded_everywhere`; `snapshot_transcript_refuses_a_prompt_refusal`.
   - Supervisor tests: `a_prompts_id_reaches_the_queue_and_echo_but_never_the_agent`;
     `launch_and_replayed_prompts_carry_no_id`; `cutting_a_prompt_keeps_its_id`;
     `a_queued_prompts_id_survives_adoption`; `a_damaged_prompt_id_costs_one_event_or_the_checkpoint` (too long and not
     a string: in the transcript one notice and the rest kept, on a waiting prompt unreadable); the format test that
     older headers refuse the field, and golden adoption; in `direct_stream.rs`,
     `a_refused_prompt_is_named_and_other_refused_input_is_a_warning`. Extend
     `queue_updates_and_phase_changes_never_enter_the_transcript` with a `PromptRefused` (`Transcript::push` is a
     `matches!` list, so the compiler won't point out a missing variant), and have
     `a_prompt_is_delivered_to_a_direct_agent_and_its_status_is_listed` also check that the echoed `UserPrompt` has an
     ID. Keep `a_queue_entry_measures_as_the_protocol_measures_it`.
   - e2e, in `direct_agents.rs`: extend `queued_prompts_outlive_their_viewer_and_a_supervisor_restart` to see the same
     ID in the snapshot before and after.
   - Spec: the proto, supervisor and checkpoint rules marked PR 1 below, with the interim wording of R-A70GF and
     R-F20D9, so that no rule is false between the PRs. Update the summary allowance's reason in
     `crates/farhelm-proto/src/direct_agent/CONTRACT.md` ("the other 9 rule summaries" becomes 10, with the size
     measured again). Also an `[[owns]]` entry for each new fixture, the new tests in the `enforced_by` of the rules
     they check, and HISTORY entries in `spec-lore/crates/farhelm-proto/HISTORY.md` (the bump, and that the app relies
     on the ID coming back) and `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` (R-AE47K: the ID, in
     place or as a new format, and why). A `kind: none` fragment (a protocol bump alone).
2. `plan/direct-agent-prompt-ids/02-settle-by-id` — `fix: tell direct agent prompts with the same text apart`. The app
   settles by ID and the content matching goes.
   - New tests in the app's `tests.rs`: `a_refused_prompt_comes_back_at_once` (alone on its way; empty editor and draft;
     Escape works afterwards); `refusals_arriving_one_by_one_are_all_accounted_for` (a draw between each: three with an
     empty editor; two with a draft, one of them with a file; two with the draft cleared in between; a refused prompt
     named beside a draft, then a second one cut off by a reattach, and then one taken back);
     `a_later_prompts_refusal_leaves_an_earlier_one_sending` (two on their way, the later one's refusal comes first, the
     earlier one stays `sending…`, and its own echo then settles it);
     `a_refusal_names_the_right_one_of_two_identical_prompts`; `another_windows_identical_prompt_settles_nothing`;
     `a_lost_prompt_matching_earlier_history_comes_back` (with text, and with files alone);
     `a_cut_off_retraction_settles_by_id` (one case for each outcome above, a prompt with no ID that the queue still
     lists included); `a_replacement_run_accounts_for_each_cut_off_prompt_by_id` (two on their way, one delivered; three
     on their way, none shown, the first named and two counted and all in the prompt history; a replayed transcript
     without IDs; a Restart whose host was gone, with no transcript; a refused prompt still waiting to be put back keeps
     today's words, with a cut-off one counted; a history count already showing when the Restart comes is included in
     the new note).
   - Five tests change only the note they expect, to the new words:
     `a_restart_names_an_attachment_only_prompt_rather_than_taking_it_for_an_earlier_one`,
     `a_replacement_run_drops_prompts_on_their_way_with_a_note_even_without_a_separator`,
     `a_replacement_run_drops_a_cut_off_prompt_rather_than_putting_it_back`,
     `a_closed_replacement_names_the_prompt_the_restart_left_unsent` and
     `an_unknown_run_is_never_taken_for_the_queues_run`. Where one has several prompts on their way, the note also
     counts the others. `a_replacement_run_drops_a_prompt_still_waiting_to_be_put_back` keeps today's words.
   - Tests that assert the old gaps change with the rule: `a_refused_prompt_alone_holds_escape_back_but_not_ctrl_c`,
     `a_warning_ends_sending_and_leaves_the_prompt_unsettled`, `motion_returns_after_a_warning_that_was_not_a_refusal`
     (an ordinary warning no longer stops `Sending`), and
     `a_cut_off_retraction_that_may_have_gone_is_named_not_put_back` (its named case moves to a trimmed transcript). The
     order rule's tests (`a_refused_prompt_comes_back_once_a_later_one_settles`,
     `a_refusal_is_inferred_from_a_later_prompts_echo`, `a_refused_prompt_meeting_a_draft_is_named_not_put_back`,
     `several_refused_prompts_with_files_say_which_files_to_attach_again` and
     `a_new_dropped_prompt_warning_takes_precedence_over_the_history_count`) stay, with the refusal message itself
     missing.
   - Every put-back, note and `/clear` test R-A70GF cites must still pass with only its message builders changed, except
     the tests named above.
   - Spec: R-A70GF, R-DBDAA, R-F20D9, R-P2FZ3, R-ATSYP and the viewer's sentence in R-6A50T. Measure R-A70GF's summary
     against the desktop module's allowance reason again. Update every `enforced_by` line that cites a renamed or
     removed test, in R-A70GF, R-F20D9, R-DBDAA and R-ATSYP, and add the new ones. HISTORY entries in
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (the retired gaps, the new one for a prompt saved
     without an ID, and the 2026-12-22 entry on `Sending`, which rested on a refusal that names no prompt) and
     `spec-lore/HISTORY.md` (R-ATSYP and R-P2FZ3, with the maintainer's decision as source). A `fixed` fragment.
   - Removes `trailing-bind-run-single-prompt-reached-supervisor.md`,
     `trailing-cutoff-retraction-text-only-collision.md` and `trailing-clear-undelivered-arms-expected-dispatch.md`.
     Narrows `trailing-replacement-run-drops-attachment-only-prompt.md` to any blank warning that still reproduces
     (remove it if none does), and `trailing-closed-run-cutoff-retraction-maybe-sent.md` to a trimmed transcript or a
     prompt with no ID. Update `review_feedback_queue/INDEX.md`. Remove the TODO entry.

## Validation

- PR 1: `cargo nextest run -p farhelm-proto`,
  `-p farhelm-supervisor -E 'test(direct_agent::) + test(direct_agents::) + test(direct_stream::)'`,
  `-p farhelm-helm-client`,
  `-p farhelm-helm -E 'test(attention::) + test(a_direct_agent_attachments_prompt_clears_the_blocked_mark)'`, and the
  `direct_agents` e2e module, through `scripts/record-test-run.py`. Build the workspace with all targets, since the
  message types are used widely.
- PR 2: the GUI crate's `direct_agent` tests and `terminal::set` tests, which cover parked surfaces with prompts on
  their way, plus its direct agent golden images. No golden image should change.
- `python3 -B scripts/spec-for check`, clippy and formatting, per `.agents/validation.md`.
- Don't run the live agent drift tests (they must still compile), or tests of provisioning, the installer or terminal
  hosts.
- The app's wording changes in one note, so the plan-end user-facing text review applies.

## How to run this goal

- **Checkout.** Confirm that the nearest checkout is one of `scode/farhelm`. If not, stop and write nothing. Paths here
  are relative to its root.
- **Resuming.** Your working log is the record `plan/direct-agent-prompt-ids`: find its `log.md` with
  `cargo xtask records path plan/direct-agent-prompt-ids` once you hold the claim. If it exists, read it, check it
  against the open PRs and resume. Follow the `agent-resumeable` skill with that file.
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
  `farhelm-plan-direct-agent-prompt-ids-watchdog.json` in the parent directory of the checkout. Run its `check` before
  each heavy launch, act on shortages, and stop it at the end.
- **Decisions.** Log each consequential choice in the working log as DECISION, with the alternatives.
- **No questions.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
  and log a fork that stays within this goal. When something needs a decision only the maintainer can make (a wider
  scope, a weaker guarantee, a rule change not listed below), block as `plans/.agents/executing.md` describes. Things
  worth knowing and possible follow-ups go in the report.
- **Conventions.** Commit messages, changelog fragments, code rules and documentation follow `AGENTS.md`. Don't edit
  user docs pages. Leave a pointer in `website/docs-notes.d/` only for something a docs writer could miss.

## Done

Every PR above exists as a draft, has passed its review gate, and together they meet the acceptance criteria. The latest
`## Decisions` entry, if any, is satisfied. Delivering the report is your closing step, not part of the goal.

## Spec compliance

Checked again during execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). Follow-ups to a
review go by `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that isn't listed here and needs
the maintainer is a block.

### Must honor

- R-PXT0D: input is never resent.
- R-AF6SM, R-KMQPJ: another protocol version is refused at the hello, with a clear error.
- R-7H7DZ, R-HECB1, R-JS9B1, R-5V0X2: no shim for a mismatched version.
- R-GHG95, R-BHMV9, R-62WE3, R-Y8JWQ: the bump is required and is no reason to bend the design.
- R-W3HK1: an unknown field is tolerated, an unknown `t` is not.
- R-QFDQ8: the helm reads only an input's `t`.
- R-7KWMV: snapshots stay within the stream's bound with the queue listed whole, and the app and the supervisor measure
  a queued prompt alike, ID included.
- R-77XBE: every ID is bounded and has no control characters.
- R-BXCXR: one sample per message variant.
- R-PS4ZX: the queue's bytes, ID included, stay within what one step may send.
- R-ZE9PQ: live-only messages never enter a transcript.
- R-05KGH: a refusal stays off the runtime's event channel, which the snapshot is paired with.
- R-HCKBW: a refusal comes in no order relative to other inputs' events, so it never settles another prompt.
- R-KTME5: a Restart whose old host is gone carries no transcript.
- R-G31KT: pausing a stream never drops the agent's events.
- R-0GZCQ: every refusal that arrives shows its reason.
- R-48NJ4: each attachment starts with its one snapshot, so a refusal never precedes it.
- R-1S9PD, R-RBT5F: a prompt and its files come back only into an empty editor, never over what the user is typing.
- R-0STE1: `Sending` replaces `● Ready` only while a prompt is on its way to an idle agent.
- R-Q6JN1, R-MQ6EB: recordings and the prompt's bounds don't change.
- R-48XTJ: no per-harness branch in shared code.
- R-A2BX8, R-D5JYH: every older checkpoint is accepted, and the agent host and its protocol don't change.
- R-E4NJS: another agent's prompt has no idempotency key, and its ID is not one.
- R-SMCM7, R-F64VS, R-4DGJ9, R-STXSN: record the maintainer's decision, and change product and module rules together.
- R-S4ME6, R-D4659: when a prompt goes mid-turn, and how another agent's is delivered, don't change.
- R-K9N6P: the ID stays out of ACP.
- R-5519D: running sessions survive the update.
- R-CZFGC: the surface stays parked while a prompt or its only note is unsettled.
- R-67S0N, R-TVR0D, R-BN9KY, R-KT45S: the refusal's reason is untrusted text, and an ID from a host can only settle a
  prompt on that session.
- R-650Q4: a prompt and a take-back reach viewers only as checkpoints allow today.
- R-BWGME, R-QHC43: `/clear` discards the host's queue, and a prompt sent before it that shows nowhere stays uncertain.
- R-TK73X: a Restart carries the transcript, IDs included, and a load's replay takes its place.
- R-GTBE3, R-4DZA6: input keeps its order, which the order rule needs.
- R-FTVTY, R-HADPJ: frozen fields are strict, transcript parts tolerant.

### Must change

All of these follow from the maintainer's decision. The Restart gap and its note, marked below, were approved word for
word on 2026-12-22. None is about approvals or another security-critical rule.

- **R-A70GF and R-F20D9, interim wording**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 1. The answers
  name the prompt from PR 1 on, and the app reads the name from PR 2 on. PR 2 replaces all three.
  - R-A70GF: "comes back only as a warning that does not name it" becomes "comes back only as a warning, since the app
    does not yet read the ID that names it".
  - R-A70GF: "the supervisor's answers name no prompt the app sent, so they are matched by content" becomes "the app
    does not yet read the IDs in the supervisor's answers, and matches them by content".
  - R-F20D9: "since a refusal names no prompt" becomes "since the app does not yet read which prompt a refusal names".
- **R-A70GF**, same file, PR 2. Quotes are of today's text, before PR 1's interim wording:
  - Current text: "Accepted gap: a prompt the supervisor refuses comes back only as a warning that does not name it.
    With no later prompt sent on the same attachment, it shows `sending…` until the next reattach's snapshot settles it,
    and Escape, whose newest prompt is then still on its way, does nothing meanwhile; Ctrl+C still cancels." New text:
    "Each prompt carries an ID the app makes for it, and only an answer or a row naming that ID shows that it arrived. A
    refusal names it too, and hands it back at once. Accepted gap: a refusal dropped past the attachment's backlog
    (R-1RGP7) leaves its prompt `sending…`, and an idle agent's activity line `Sending` (R-F20D9), until the supervisor
    echoes or queues a later prompt of the user's or the next reattach settles it, and Escape does nothing meanwhile."
    Keep "It holds up no later prompt and is never resent (R-PXT0D)."
  - Current text: "A prompt still on its way when a later one sent on the same attachment settles was refused, since the
    supervisor handles one attachment's input in order (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`,
    R-HCKBW): it is handed back the same way, with a note saying the host did not take it." New text: "A prompt still on
    its way when the supervisor echoes or queues a later one sent on the same attachment was refused, since the
    supervisor handles one attachment's input in order (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`,
    R-HCKBW): it is handed back the same way, with a note saying the host did not take it. This covers a refusal dropped
    past the backlog. A later prompt's refusal says nothing about an earlier one, which may have run, since a refusal
    can overtake that prompt's answer (R-HCKBW). Prompts handed back one after another, for whatever reasons, share one
    note, which accounts for each that is only in the prompt history, except when their own run closes, where the note
    names only the first (below)."
  - Remove: "The activity line stops saying `Sending` at the next live warning, which may be that refusal (R-F20D9).
    Another viewer's prompt with the same text and attachments as a later one of ours can settle that one first, and an
    earlier one of ours still on its way is then handed back as refused."
  - Remove: "Accepted gap: a lost prompt whose text and attachments equal one of the snapshot's newest prompts it is
    settled against (as many as were cut off) reads as delivered."
  - Remove the whole gap beginning "Accepted gap: the supervisor's answers name no prompt the app sent, so they are
    matched by content".
  - Current text: "it was delivered if one of the snapshot's newest prompts has its text and attachments, held if the
    snapshot's queue lists it". New text: "it was delivered if the snapshot's transcript has a prompt with its ID, held
    if the snapshot's queue does".
  - Current text: "A held prompt the supervisor sends on is announced by the update that drops it, and its `UserPrompt`
    is taken for that prompt, not for a newer one on its way with the same text." Remove.
  - Current text: "only when the snapshot holds no such prompt and shows the whole transcript of this conversation with
    no prompt of its text, and is otherwise named". New text: "only when the snapshot shows the whole transcript of this
    conversation with no prompt of its ID there or in the queue. A prompt shown in either needs nothing. Any other is
    named". The sentence's end, ", or, when the run is closed, named as dropped.", stays. Add, as a paragraph of its own
    so that the `/clear` sentence still reads on from the one before it: "Accepted gap: a prompt saved without an ID
    can't be looked up, so its cut-off take-back is always named, or named as dropped on a closed run, even if the queue
    still lists it." _Approved by the maintainer (2026-12-22)._
  - First sentence: after "or a live queue update listing it (the supervisor holds it, ... or it was taken back)" add ",
    or a refusal naming it (it was not taken)".
  - Add: "Accepted gap: a prompt delivered while the app was away, whose row was since trimmed or wiped by another
    viewer's `/clear`, reads as unsent and is handed back like any other cut-off prompt, or, on a closed run, dropped
    and named as unsent." The maintainer's decision covers it.
  - Current text: "A prompt cut off by that reattach that the replacement's snapshot shows neither sent nor held is
    dropped and named first, rather than handed back with a note that would not say a different run would take it; so is
    one an earlier reattach settled as unsent that is not back in the editor yet." New text: "A prompt cut off by that
    reattach that the replacement's snapshot shows neither sent nor held never goes back to the editor, where the note
    would not say that a different run would take it. The note says that the agent restarted before confirming it, names
    the first such prompt and counts the others, and all of them go to the prompt history. One already handed back that
    is not in the editor yet is named first instead, as not sent, and the others are counted." _Approved by the
    maintainer (2026-12-22)._
  - Add: "Accepted gap: a Restart can leave no row with the ID of a prompt the old run got. A `session/load` replay
    replaces the transcript with rows that have no IDs, and a Restart whose old host was gone carries no transcript
    (R-KTME5). A prompt cut off by that reconnect is then named or counted as unconfirmed even if the old run got it."
    _Approved by the maintainer (2026-12-22), as is the note's change_ from "The agent restarted, so this prompt wasn't
    sent: " to "The agent restarted before confirming this prompt: ". The new note is for a prompt cut off by the
    reattach. A prompt that was waiting to be put back keeps today's words, "The agent restarted, so this prompt wasn't
    sent: ", since the host had refused it or given it back, or an earlier snapshot had already settled it as unsent.
  - Current text: "A new warning naming a dropped prompt still takes precedence." New text: "A warning naming a prompt
    dropped because its run closed still takes precedence over that count. A Restart's note adds the count to its own."
  - In the setting-change paragraph, "and the first of the prompts dropped or replaced all stay" becomes "and the note
    about prompts dropped or replaced all stay".
  - Stays: the gap about a `/clear` from another viewer during the reconnect, and the one about replacing the entire
    put-back prompt's text.
  - Summary. Current text: "Beyond R-PXT0D, nothing is resent: an in-flight prompt settles on the supervisor's answer,
    returns refused once a later one settles, or on reattach by the snapshot, put back (a cut-off retraction only if it
    never went) or named beside a draft (uncertain after `/clear`); new runs and closed sessions drop it with a note."
    New text: "Beyond R-PXT0D, nothing is resent: each prompt carries an ID, and only an answer or row naming it shows
    that it arrived. It returns refused when the supervisor refuses it, or once it echoes or queues a later one of ours.
    On reattach the snapshot settles it: put back (a cut-off retraction only if it never went), named beside a draft, or
    uncertain after `/clear`; new runs and closed sessions drop it with a note." Further on, "unless a new
    dropped-prompt warning takes precedence" becomes "unless a closed run's dropped-prompt warning takes precedence".
    The rest stays.
- **R-DBDAA**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 2 except the first:
  - PR 1. "one still on its way to the host's queue (which has no id yet)" becomes "one still on its way to the host's
    queue (which has no queue id yet)". Correct the code docs on the Escape target the same way.
  - Current text: "since a rebuilt queue's ids are fresh (R-ACCKR) the new snapshot settles it by content". New text:
    "since a rebuilt queue's ids are fresh (R-ACCKR) the new snapshot settles it by the prompt's own ID".
  - In the same passage, replace everything from "still held, it never went" through "a closed run names it as dropped."
    with: "Still held, it never went and the user can press again. In the transcript, it went to the agent and nothing
    comes back. In neither, it was taken back and its confirmation lost, or its row is gone: only a snapshot showing the
    whole transcript of this conversation rules the second out, and only then does it come back into the editor. Any
    other is named, and so is any prompt without an ID, even one still held (R-A70GF's accepted gap), and kept in the
    prompt history, never put back, since Enter could run it twice; a closed run names it as dropped."
  - "A prompt can still show as sending after a refusal (R-A70GF)" becomes "A prompt can still show as sending after a
    dropped refusal (R-A70GF)".
  - "Another prompt, a warning or a phase change consumes it without sending." becomes "Another prompt, a warning, a
    refusal or a phase change consumes it without sending."
  - Current text: "While a refused prompt still shows as sending, it is the newest prompt on its way, so Escape does
    nothing until a later prompt settles and hands it back or a reattach settles it; Ctrl+C still interrupts (R-A70GF's
    accepted gap)." New text: "Should a refusal have been dropped (R-A70GF's accepted gap), its prompt is still the
    newest on its way, so Escape does nothing until the supervisor echoes or queues a later prompt or a reattach settles
    it; Ctrl+C still interrupts."
- **R-F20D9**, the app's direct agent `CONTRACT.md`, PR 2. Current text: "A live warning or error notice (`OutputLost`
  included) ends it for the unsettled prompts sent before that notice, since a refusal names no prompt (R-A70GF)." New
  text: "A refusal of that prompt ends it, and so does an `OutputLost` notice for the unsettled prompts sent before it."
  Also "until its echo, the queue update that lists it, or a new snapshot settles it (R-A70GF)" becomes "until its echo,
  the queue update that lists it, its refusal, or a new snapshot settles it (R-A70GF)".
- **R-P2FZ3**, `CONTRACT/direct-agents.md`, PR 2. Current text: "or the agent or the connection stops (an unrelated
  warning can end it early, R-A70GF)". New text: "or the agent or the connection stops (lost agent output can end it
  early, R-F20D9)".
- **R-ATSYP**, `CONTRACT/direct-agents.md`, PR 2. Current text: "A prompt the host refuses comes back the same way once
  a later prompt of the user's reaches the host; with none after it, it shows as `sending…` until the app reconnects,
  and Escape does nothing meanwhile, while Ctrl+C still cancels." New text: "A prompt the host refuses comes back the
  same way at once."
- **R-HCKBW**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1. Current text: "A refused input causes no
  event; its warning goes to that viewer alone on its own path". New text: "A refused input causes no event; its
  refusal, which names the prompt when it was one and is a plain warning otherwise, goes to that viewer alone on its own
  path". Summary: "runtime refusals warn without closing (bounded backlog, R-1RGP7)" becomes "runtime refusals go to
  that viewer alone without closing, naming the prompt when it was one (bounded backlog, R-1RGP7)", and "(refusal
  warnings excepted, detail)" becomes "(refusals excepted, detail)". Also in PR 1, since it is already how the app
  behaves: "The desktop app reads a prompt still unanswered when a later one of its own is answered as refused" becomes
  "The desktop app reads a prompt still unanswered when a later one of its own is echoed or queued as refused".
- **R-ACCKR**, same file, PR 1. Current text: "Checkpoints keep no id, so their formats stay as they are (R-AE47K)". New
  text: "Checkpoints keep no such id (the ID the app gave the prompt is kept, R-AE47K)".
- **R-AE47K**, same file, PR 1. The quotes below are of the rule as `acp-gap-stale-tool-actions.md` leaves it. Add, with
  N the format chosen above and the new rule below cited by its ID: "Format N also keeps the ID the app gave a waiting
  prompt (<new rule>), optional, as a frozen field of `AcpState.queued`'s entries. Under formats before N refuse even a
  null one on a waiting prompt (R-HADPJ), and restore waiting prompts without an ID. On a waiting prompt under format N,
  an ID that isn't a valid stream ID makes the checkpoint unreadable (R-HADPJ). In the transcript and `set_aside` it is
  an ordinary part of the event, so an event with such an ID counts as one that can't be read (R-HADPJ)." Then correct
  the text around it, by the case that applies:
  - Format 7 is unreleased and extended in place. "Its only addition to format 6's frozen state is optional
    `tool_state_lost` on `AcpState` (R-2G0T3)." becomes "It adds two optional things to format 6's frozen state:
    `tool_state_lost` on `AcpState` (R-2G0T3), and the waiting prompt's ID below."
  - Format 7 is released, so N is 8. "Format 7 is what this build writes. Its only addition to format 6's" becomes
    "Format 8 is what this build writes. Its only addition to format 7's frozen state is the waiting prompt's ID below.
    Format 7 is still read and adopted. Its only addition to format 6's". Extend to format 8 every range that ends at 7:
    bad recordings on a waiting prompt ("formats 6–7"), kept observations ("Formats 5–7") and refused `open_tools`
    ("formats 3–7"). Extend `state_fits_format` and restore by the same ranges.
- **R-6A50T**, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`:
  - PR 1. Before "A viewer whose prompt's fate a reconnect cut off" add, citing the new rule below by its ID: "A held
    prompt and its `UserPrompt` each carry the ID the app gave the prompt (the supervisor's own for another agent's
    prompt, R-D4659), absent where <new rule> says. A refused prompt is named by a live-only message to the viewer that
    sent it."
  - PR 1. Current text: "Refuse a transcript containing a snapshot, `PhaseChanged`, `QueueUpdated` or `TurnUncertain`.
    The latter three are live changes to state the snapshot already supplies." New text: "Refuse a transcript containing
    a snapshot, `PhaseChanged`, `QueueUpdated`, `TurnUncertain` or `PromptRefused`. The first three of those live
    messages change state the snapshot already supplies, and a refusal answers one viewer's input."
  - PR 1, summary. "No nested snapshot or replayed phase, queue or uncertainty change." becomes "No nested snapshot,
    replayed phase, queue or uncertainty change, or prompt refusal." "held prompts with ids" becomes "held prompts with
    the supervisor's ids and the app's prompt IDs".
  - PR 1. "Each held prompt carries an id the supervisor gave it" becomes "Each held prompt carries a queue id the
    supervisor gave it", and "so a viewer takes ids from its latest snapshot" becomes "so a viewer takes these ids from
    its latest snapshot".
  - PR 2. Current text: "A viewer whose prompt's fate a reconnect cut off therefore finds it in the transcript or among
    the held prompts, and calls it unsent only when it is in neither (R-PXT0D). If a clear followed that send and
    neither shows it, its fate stays uncertain (R-A70GF)." New text: "A viewer whose prompt's fate a reconnect cut off
    therefore looks for that ID in the transcript and among the held prompts. It never treats the prompt as unsent when
    the ID is in either, nor as delivered when it is in neither (R-PXT0D). In neither, it may still have been delivered:
    its row can have been trimmed, or be missing after a Restart (R-A70GF). If a clear followed that send and neither
    shows it, its fate stays uncertain (R-A70GF)." PR 1 leaves it alone, since the app still settles by content there.
- **R-MG4R6**, same file, PR 1. In the vocabulary sentence, "the user's prompt as sent or as a load replays it" becomes
  "the user's prompt as sent or as a load replays it, the refusal of a prompt a viewer sent". In the summary, "live
  changes to both, prompt retraction," becomes "live changes to both, prompt retraction and refusal,".
- **New rule for a prompt's ID**, same file, "What the stream carries", PR 1. No current rule. Give it an ID the way the
  spec tree does, and put the new proto and supervisor tests in its `enforced_by`.
  - Summary: "Every prompt an app sends carries an ID the app makes, unique across apps and sends. The supervisor
    returns it unchanged on the held prompt, the `UserPrompt` and a refusal, never gives it to the agent, and doesn't
    check it for repeats."
  - Detail: "The ID is required on the send input and bounded like every identifier (R-77XBE). It is absent on a
    launch's first prompt, on `session/load` history and on a prompt saved before IDs. A prompt from another agent gets
    one from the supervisor. It counts toward the queue's measure (R-7KWMV). It is not the held prompt's `id`, which the
    supervisor assigns and changes (R-ACCKR) and which a retraction quotes. Nothing is ever resent (R-PXT0D), so a
    repeated ID is not looked for."
- **R-1RGP7**, `crates/farhelm-proto/CONTRACT.md`, PR 1. Current text: "The supervisor's notices refusing a viewer's own
  input are not the agent's events: an attachment holds a few of them, and while its viewer sends faster than they go
  out, refusals past that are dropped, whatever their reason; the viewer already has warnings waiting." New text: "The
  supervisor's refusals of a viewer's own input are not the agent's events: an attachment holds a few of them, and while
  its viewer sends faster than they go out, refusals past that are dropped, whatever their reason; the viewer already
  has refusals waiting. A dropped refusal of a prompt is settled later (R-A70GF)." The bound and the summary don't
  change.

### Concern checklist

- Supervisor wire (R-3BX7G): yes. Contracts opened: `crates/farhelm-proto/CONTRACT.md` (R-AF6SM, R-GHG95, R-BHMV9,
  R-62WE3), `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `crates/farhelm-helm/src/sessions/CONTRACT.md`
  (R-4DZA6, relayed unchanged) and the app's direct agent `CONTRACT.md` and `INTERNALS.md`. Read in summary:
  `crates/farhelm-proto/src/grid/CONTRACT.md`, `crates/farhelm-proto/src/launch/CONTRACT.md`,
  `crates/SHARED/agent-relay.md`, `crates/SHARED/agent-credentials.md` and `CONTRACT/durability-and-upgrades.md`. The
  grid stream, stored launches, the relay and the credential files don't change. It is a bump, with no fallback.
- Terminal and agent host wire (R-6D400): yes, through the checkpoint only. Contracts opened:
  `crates/agent-host/CONTRACT.md` (the host stores the checkpoint without reading it), `SHARED/running-sessions.md`,
  `crates/terminal-host/CONTRACT.md`, `crates/farhelm-terminal-emulator/CONTRACT.md` and R-AE47K. Read in part:
  `crates/terminal-host/SPEC.md` ("Change policy"), and the summaries of
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md` and `CONTRACT/durability-and-upgrades.md`. The host frames, client
  tags and terminal snapshots don't change.
- Release site and web (R-RDJKN): no.
- Persisted state (R-ZM4W8): yes, the checkpoint (R-AE47K, R-HADPJ, R-FTVTY). Contracts opened:
  `crates/farhelm-helm/src/store/CONTRACT.md` and `crates/farhelm-supervisor/src/store/CONTRACT.md`. Read in summary:
  `CONTRACT/durability-and-upgrades.md` and `CONTRACT/settings-and-preferences.md`. No database schema, preference or
  default changes.
- Running sessions (R-QMPWJ): yes. Contracts opened: `SHARED/running-sessions.md`, `crates/terminal-host/CONTRACT.md`,
  `crates/agent-host/CONTRACT.md` and `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`. Read in summary:
  `CONTRACT/durability-and-upgrades.md`. Every older checkpoint stays readable, and its queued prompts and transcript
  have no IDs. A take-back of such a prompt that a reconnect cuts off is always named, even if the queue still lists it
  (R-A70GF's accepted gap). An app old enough to have sent them can't connect any more, so nothing on its way is left to
  match.
- Installer and updater layout (R-C5698): no.
- What an older or newer component sees: yes. The bump, a new message, and further golden checkpoints beside the old
  ones.
- What survives a restart: yes. A queued prompt keeps its ID across a supervisor restart. Prompts on their way live only
  in the app and are lost when it quits, as today.
- CLI surface, or what an agent sees: no. The ID never reaches the agent.
- New outbound connection, credential, trust decision or destructive action: no.
- Per-harness or per-provider branch: no.

## Release note

No release note needed.
