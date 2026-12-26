# Direct-agent surface: internals

Rules for changing the direct-agent surface: what Escape and Ctrl+C take back, how folds persist, how the transcript
follows its newest rows and how much of it is kept, where focus goes and how the keyboard scrolls, which keys answer a
permission request, how attachments reach a prompt, how a draft outlives the view, what a copy holds, and how a row's
links are found and followed.

## Summary

**Prompts**

- R-DBDAA: Beyond R-ATSYP, once past the guard and active dictation (R-Y35VV), a fresh press of Escape puts an open form
  away, then stops the turn of a newer prompt of the user's own still on its way, or else takes back only the newest
  host-queued prompt shown, restoring it on confirmation, or with none shown stops what is shown: the turn of a prompt
  on its way to the agent (one the supervisor echoed included), or else the open turn, or with no turn a permission
  request or a pending change (a stale press is a no-op). Ctrl+C clears draft text first and otherwise stops the turn,
  except while a form waits. A stop names its target. Only a stop for a prompt echoed while the agent starts, or for one
  without an ID, waits for that turn's start (detail).

**The transcript**

- R-Z072P: Skip leading unquoted blank prose lines (empty or ASCII spaces after layout) outside tables and fenced code
  as each reply grows. Keep indentation, interior and trailing blank lines. The first retained row gets the bullet and
  any age. Without one, draw neither and still count the reply for grouping and turn completion.
- R-W4Y0S: Manual folds, full-body expansion and lines opened to their full text survive updates and reattachment. A
  growing line closes unless its new text already has an open fold. Identical lines share a fold. Work-group folds,
  exploration-group folds, drawer folds and full-body folds are stored apart, and closing the outer row leaves the rest
  untouched. Exploration folds follow surviving calls, and work folds surviving calls and thoughts, across appends,
  trims and snapshot cuts, even once a Restart separator is gone. Conflicting choices split a group, and a thought's
  choice never passes to another thought: a reattach drops the choices whose numbering a cut, a Restart or a load may
  have moved (exceptions after lost output and after a `/clear` in detail). A settled form's row (R-YC4WY) keeps its
  fold by its form.
- R-Q76YA: Bottom-align short transcripts above the prompt with a non-interactive leading gap (`max(0, V - H)` for
  viewport height V and content height H, vanishing on overflow without placing rows above offset zero, counted once in
  row layout). Follow newest rows via explicit state (bottom/clamp/End/pill/send/`/clear` sets; upward scroll clears);
  otherwise preserve the reader's row and count appended rows on `↓ N new lines`, excluding folds, expansion,
  regrouping, work-group label changes and turn settlement (gaps in detail). Opening a work group suspends following,
  keeps a short transcript bottom-aligned, holds its header in place through overflow as far as the scroll bounds allow,
  and keeps a clamp or a short transcript from resuming it, until the user closes the group or goes to the newest rows.
  When rows get another height, because the pane's width, the text size or a table's columns changed, keep the first
  surviving readable logical row below any pinned heading at its pixel inset where possible. Count logical rows within a
  reply separately. Reclassification, delimiter removal, wrapping and sticking are not new output. Panning never sets
  following. Leaving out the call a settled form came from (R-YC4WY) is not new output either.
- R-9AFFA: Trim oldest items to three-quarters past 8192 items or 2 MiB (keeping the newest, the item that only refusals
  of this viewer's input follow, and shown startup notices, excluding waiting permission requests). Count rows lost from
  the two-level grouped layout, never a header that survives, and prune both group folds with the members they are on. A
  closed work group is one row whose contents are not laid out. Rebuild rows on generation bumps, reusing unchanged
  index entries. A work-group header is the same row only while everything it says is the same. Clock ticks leave
  generation, row identity and selection alone (detail). Keep each row's exact height from frame to frame, apart from
  its content and from what is drawn, and measure it again only once something it depends on may have changed (detail).
  While assistive technology is not active (`!window.is_a11y_active()`) and no test driver looks
  (`!window.driver_enabled()`), leave out the rows, except a table's heading, that are out of reach and whose height is
  known, with blank space of exactly that height in their place. Within reach are one view's height beyond the view and
  whatever a pane that gets higher or wider could show in the same frame, so that no frame shows that space (detail).
  Panning redraws without rebuilding row content. Keep sparse rows sparse, bound per-table adaptive sizing evidence and
  live rescoring (retaining no `ShapedLine` per cell, zero rescoring on clock/spinner ticks), and retire horizontal and
  sizing state with its table occurrence (dropping stale evidence on replacement, eviction or metric change). A waiting
  form is held apart from the items too, and a trim never touches it.

**Focus**

- R-40VYY: Focus on the surface's handle forwards to the prompt editor (or the transcript scroll stop once closed); an
  inert surface keeps none. With a form in the editor's place (R-YC4WY), it goes to the editor until the user takes the
  form up, then to the form.
- R-7Q1B1: Transcript, permission details and the upload strip each have a named scroll stop; Shift+Tab from the editor
  reaches the transcript (even with the slash menu open); Shift+PageUp/PageDown scroll from the editor. Fold rows, group
  headers, body toggles, link labels, shortened paths and the surface handle are not tab stops. Overflowing answers
  scroll from their buttons even while busy. Only fully visible, presented options can answer. A reply table's controls
  come before the transcript in forward Tab order and hand focus back to it when they disappear, and a table's stop
  splits its axes (R-2ZY9Q). An open form (R-YC4WY) is one more named stop that scrolls, with its steps, text field and
  buttons as ordinary stops.

**The slash-command menu**

- R-51AQN: Beyond R-QHC43, the never-focus slash popover opens only on user edits of a one-line `/` draft, separates
  Farhelm's built-ins from agent-advertised commands by origin (mark, section header, pill and accessible prefix) with
  Farhelm-first precedence on duplicate names, holds highlight by row identity, which the arrows move over the rows last
  shown for the draft (else those drawn now) and pointer hover never moves, only shading a row for clicking (R-9GM3R).
  Escape closes the menu until the next edit. During dictation it cancels dictation and leaves the menu open. Built-ins
  never queue and `/clear` keeps chips (withdrawn, hidden, lost or unseen default pick refusals, an agent command whose
  completion reads as a choice query, and click presentation, cancellation and reconnect guards, in detail). A recalled,
  put-back or retracted submitted prompt stays a prompt until its leading name is edited or what is typed after it
  brings up Farhelm's `model` or `effort` choices. The same holds for a voice preamble inserted into an empty draft
  (R-27FD6). An open menu keeps a form from opening in the editor's place (R-YC4WY).

**Keys, attachments, drafts and copy**

- R-K1HWE: Beyond R-N40W8, read answer keys in root `capture_key_down` and editor arrow/Enter hooks against the executor
  clock's 400 ms guard; ignore repeats, IME composition, and plain keys without native key identity (mapping, cover,
  inactivity and hide resets in detail). Keys and clicks require a wholly visible, presented option in an uncovered,
  active window, and permission options plus form Submit/Decline/Cancel buttons set `Button::first_click_only(true)`
  (with `click_count <= 1` in their capture press checks) while form navigation stays fast. A key scrolls to a hidden
  answer without taking it. Draw the buttons busy and hide the line of keys while `ask_ready` refuses; an approval card
  puts its reason there (detail). What sends or refuses a form (R-YC4WY) keeps the same guard, and before the user takes
  the form up, everything that could be typing goes to the editor (detail). While `dock_ready` refuses, draw those
  actions busy and hide the key hint. On a live form that isn't sending, explain a waiting approval card there, in hover
  help and in spoken names. Both guards redraw at expiry and a cover cancels even a pending presentation.
- R-1S9PD: Drafts share 32 attachment slots across chips and in-flight uploads; refuse over-budget offers whole before
  upload, keep refusals beside prompt notes, send only finished chips' paths, and refuse new offers on closed surfaces
  while their draft's chips (file uploads admitted before closure that finish after it included; a dictated recording
  waits instead, R-27FD6) stay visible and removable beside the closed line unless inert (detail).
- R-F8PMQ: The editor's draft, chips and recordings are kept per UI session and session key, with the command name
  Farhelm wrote into the draft and the slash-command menu's pick over it, and a view made again opens on them; a history
  walk leaves out entries without text (blank text counts as none) and keeps the draft it set aside, never the entry it
  shows, and leaving a walk without restoring it saves a non-empty set-aside draft to the session's prompt history,
  which is kept for the UI session too (detail). What the user filled into a waiting form (R-YC4WY) is kept beside it,
  for that form only.
- R-2TX7X: What a form asks, holds and may send (R-YC4WY) is a model without GPUI (`question.rs`), which guesses nothing
  about how fields relate and tells no answer from an empty one. The view alone decides when a key or click may send.
- R-04EA0: Track the instruction dictation inserts as a byte range of the draft it went into, never of an entry a
  history walk shows. An edit that touches it drops the range for good, and other edits, including escaping a command
  name ahead of it, move it (detail).
- R-NZ6AQ: Select whole rows and copy displayed sentences (including the whole line of a cut folded row and a work-group
  header's whole summary), stats and visible times via tracked clipboard write (on a Mac from anywhere in the surface,
  unless a drawn, focused editor has its own selection). Drop selection on rebuild, fold, going inert, or edits up to
  the last selected row, except a new summary on a work-group header above it (detail). Use R-Z6HX9's table spelling
  across all cells, including offscreen ones. Selection keeps the usual metadata. Copy table writes the complete
  retained table including headings without metadata through the same tracked writer. Neither reflow nor an append below
  the selection changes it. A settled form's row (R-YC4WY) copies as any other, and an open form's text field has its
  own selection.

**Links**

- R-NFHM0: Beyond R-Z6HX9/R-99F5K, match links across styled host text (excluding recording headers, escapes, ambiguous
  fragments, anything touching a shortened path or a label that opens a line and every link in a cut folded row) via
  painted `TextProbe` layout. Require a whole attachment path and a whole disclosed target except for a Markdown path's
  `:line` suffix. A link moved under the pointer by toggling a line, any drawer, or a work/exploration group header gets
  no hover, check or click until the pointer moves. Clicks require one undisturbed primary press/release on the same
  link, with its disclosure visible when it has one. A clamped self-covering display is held back like a terminal's
  (R-8CCXS), and a refused click's explanation is raised above approval cards while its link is held back (cancellation,
  hold and tunnel rules in detail). Within tables recognize across styles only inside one cell, applying length limits
  to the original line. Never link an altered target or fragment. Use clipped painted probes, only for rows and cells
  with a link, and require the whole target in view. Discard stale hits, checks and presses on pan or reflow. Apply the
  toggle hold to links moved under the pointer by table layout or pan, keeping ordinary vertical scroll hover refresh.
  When the gap above a short transcript changes (R-Q76YA), drop a link press under way, a click that would open or close
  a line, a drawer or a group, and a hover whose link left the pointer, but arm no hold: a link that new output brings
  under a still pointer gets its hover.

## Rules

### R-DBDAA: What Escape and Ctrl+C take back

While voice dictation is active (opening or listening), Escape cancels it before the editor can retract a prompt or stop
a turn (R-Y35VV, R-X7RG1).

The editor's keys keep their usual guards and menu priority (R-REG31, R-51AQN). The held prompts Escape reads are the
snapshot's `queued_prompts`, replaced whole by each live queue update, which the supervisor sends for every change to
its queue, a prompt it sends to the agent included, ahead of that prompt's `UserPrompt` (R-6A50T, R-ACCKR). No
`UserPrompt` takes a held prompt off the list by its text, so neither a load's replay nor the launch prompt, which the
supervisor sends apart from its queue, can make the view read that queue as emptier than it is.

Each press of Escape does the first of these that the frame on screen showed, whatever the editor holds. The draft stays
as it is.

1. Put an open form away (R-YC4WY).
2. Stop the turn of the user's own newest prompt still on its way, by the prompt's ID. It is newer than every held one.
   A second press while the same prompt still shows as on its way skips this step.
3. Ask the supervisor to retract the newest held prompt, by its queue id.
4. Stop what else runs or waits: the turn, or with no turn open the permission request shown, or else the pending change
   that the activity line names (R-F20D9). A change that can't be given up (R-ZE9PQ) sends nothing, and the line then
   names the way out at once.

A press whose target has since gone, or that a prompt queued or sent since that frame has overtaken, does nothing and is
never reinterpreted as the next step. Ctrl+C never retracts, refuses a request or gives up on a change. Each retraction,
draft clear or stop needs a fresh press; ordinary copying, menu handling and typing are unchanged. The editor keeps
every Escape it acts on, a stale press and a held repeat included, but an idle one, with nothing shown to take back or
stop, goes on to close a tooltip or put focus help away (R-X7RG1, R-MJM9P). While the conversation is covered or cut off
nothing can be stopped: Escape still puts an open form away, and is otherwise the editor's only over a prompt still
shown waiting. `Answer →`, `Minimize` and `Stop turn` beside a form's line take Escape as the editor does.

One retraction waits at a time, and presses while it waits send nothing more. The queue update that names its id as
retracted confirms it, and the next draw puts the prompt's text and attachments back in the editor, a `/command` kept a
prompt (R-51AQN), but only into an empty editor: text, chips or an upload under way (R-1S9PD) started meanwhile are
never overwritten or joined, so the prompt is then named beside them and its text, if it has any, kept in the prompt
history, the note saying how many attached files to add again. An update that drops the prompt without naming it (it
went to the agent) ends the wait with nothing restored, and one naming a prompt this view did not ask for restores
nothing either. Two viewers that ask for the same prompt at once both get it back: the supervisor removes it once and
names it in the one update both receive. A reconnect cuts the wait off, and since a rebuilt queue's ids are fresh
(R-ACCKR) the new snapshot settles it by the prompt's own ID. Still held, it never went and the user can press again. In
the transcript, it went to the agent and nothing comes back. In neither, it was taken back and its confirmation lost, or
its row is gone: only a snapshot showing the whole transcript of this conversation rules the second out, and only then
does it come back into the editor. Any other is named, and so is any prompt without an ID, even one still held
(R-A70GF's accepted gap), and kept in the prompt history, never put back, since Enter could run it twice; a closed run
names it as dropped. A `/clear` from another viewer during the gap starts a conversation whose transcript cannot show a
prompt sent before it, so a prompt that went out before that clear reads as never sent and comes back into the editor
under the unconfirmed note: an accepted gap.

Escape, Ctrl+C and Stop turn go by the frame on screen (R-TS3VJ), and each stop names what that frame showed, so that
one that arrives late ends nothing newer (R-HCKBW). What a frame showed counts for its own connection only, since turn
numbers and queue ids can start again, and is forgotten whenever the conversation is covered, inert, out of view or cut
off from its stream. A press before the next frame is on screen does nothing. A closed, inert, retired or catching-up
surface cannot send.

A turn can be running before the viewer hears of its start. A prompt on its way to the agent, the user's own or one the
supervisor echoed while the agent is ready, is therefore stopped first, by the prompt's ID and at once, since input on
one attachment stays in order. An echoed prompt without an ID (R-QEZRK) can't be named, so a press waits for its turn's
start as during startup (below). One of the user's own that is bound for the queue comes after an echoed one or an
earlier one that went straight to the agent, whose turn it will wait behind. If the supervisor has queued the prompt,
Escape's stop does nothing, since the next press takes it back, while Ctrl+C's ends the older turn that the frame
showed, if it is still open. With no such prompt, or on a second press for the same one with a turn or, for Escape, a
permission request or a pending change shown, the stop names what is shown. Stop turn names the turn that its line was
drawn for, and a click that began over an earlier frame does nothing.

A live prompt during startup may be history, the launch prompt or one the supervisor just released from a hold. Only the
next event can establish that the prompt went to the agent (R-6A50T), and a launch's prompt has no ID to name. A press
then waits only for that evidence, and the stop goes out by the number of the turn that started. Repeated presses in the
same gap still send at most one stop. Another prompt, a warning, a refusal or a phase change consumes it without
sending. Snapshot history never qualifies. A replacement snapshot, a failure or loss of the attachment drops the pending
press, even if the surface later shows a turn. A prompt the user queued may have taken the turn over by the time the
stop arrives, which then does nothing. The ordinary rules for sending prompts and settling held prompts do not change
(R-A70GF).

A prompt can still show as sending after a dropped refusal (R-A70GF). A stop that names it then does nothing, and the
next press goes on to what else is shown. The stop still counts as user input (R-KAMR0, R-8XZ82). There is no retry on a
later event or attachment.

While a form waits (R-YC4WY), open or put away, and even if a permission request waits as well, Ctrl+C clears the
draft's text and sends or arms no stop. A stop would withdraw the question, which nobody means by the key that clears a
draft. Escape gets there one visible step at a time. The Stop turn button beside the form's line stops the turn at once.

enforced_by: test:tests/stopping.rs::escape_reaches_idle_with_nothing_typed,
test:tests/stopping.rs::escape_reaches_idle_over_a_typed_draft,
test:tests/stopping.rs::escape_reaches_idle_during_an_upload,
test:tests/stopping.rs::escape_leaves_a_request_that_was_not_on_screen_yet,
test:tests/stopping.rs::escape_leaves_a_request_behind_an_approval_card,
test:tests/stopping.rs::ctrl_c_stops_only_turns,
test:tests/stopping.rs::escape_works_from_the_buttons_beside_a_forms_line,
test:tests/stopping.rs::a_clear_that_cannot_be_given_up_names_the_way_out,
test:tests/questions.rs::stop_turn_leaves_alone_a_turn_that_came_under_the_press,
test:tests.rs::a_key_aimed_at_a_turn_that_just_ended_leaves_the_next_one_alone,
test:tests.rs::a_stop_right_after_a_send_names_the_prompt_and_then_the_turn,
test:tests.rs::ctrl_c_after_two_sends_stops_the_one_the_agent_got,
test:tests.rs::escape_forgets_what_it_was_shown_when_the_conversation_is_covered,
test:tests/questions.rs::escape_stops_a_turn_that_waits_on_a_form_and_ctrl_c_never_does,
test:tests.rs::escape_retracts_the_newest_queued_prompt_before_it_cancels_the_turn,
test:tests.rs::escape_aimed_at_a_queued_prompt_that_went_meanwhile_does_not_interrupt,
test:tests.rs::escape_takes_back_only_the_newest_prompt_on_screen,
test:tests.rs::escape_waits_for_a_returning_surface_to_be_shown,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::escape_waits_for_a_parked_surface_to_be_shown_again,
test:tests.rs::escape_names_a_prompt_on_its_way_and_then_takes_it_back,
test:tests/stopping.rs::escape_reaches_idle_over_a_chip, test:tests.rs::a_retracted_prompt_returns_with_its_attachments,
test:tests.rs::a_retraction_meets_a_draft_typed_meanwhile,
test:tests.rs::a_retraction_with_files_meeting_a_draft_says_to_attach_them_again,
test:tests.rs::files_added_meanwhile_keep_a_retraction_out_of_the_editor,
test:tests.rs::a_cut_off_retraction_that_may_have_gone_is_named_not_put_back,
test:tests.rs::a_dropped_refusal_holds_no_stop_back, test:tests.rs::a_refused_prompt_comes_back_at_once,
test:tests.rs::a_cut_off_retraction_settles_by_id,
test:tests.rs::a_repeat_escape_while_a_retraction_is_pending_sends_nothing_more,
test:tests.rs::another_viewers_retraction_only_updates_the_list,
test:tests.rs::a_retraction_cut_off_by_a_reconnect_settles_against_the_snapshot,
test:tests.rs::a_replayed_prompt_does_not_settle_a_held_prompt_with_its_text,
test:transcript.rs::a_prompt_with_a_held_prompts_text_leaves_the_held_list_alone,
test:transcript.rs::held_prompts_follow_the_supervisors_queue_updates,
test:tests.rs::a_pending_permission_request_holds_a_mid_turn_prompt,
test:tests.rs::a_pending_permission_request_holds_a_prompt_with_no_turn_running,
test:tests.rs::ctrl_c_clears_a_draft_and_then_cancels_the_turn,
test:tests.rs::both_keys_cancel_before_and_after_the_prompt_echo,
test:tests.rs::a_ready_relay_is_interruptible_without_a_local_send,
test:tests.rs::a_warning_does_not_settle_or_prevent_interrupting_a_send,
test:tests.rs::a_launch_prompt_needs_its_turn_start_to_confirm_one_interrupt,
test:tests.rs::a_startup_interrupt_never_stops_a_queued_prompt_that_takes_over,
test:tests.rs::a_startup_interrupt_never_stops_a_prompt_on_its_way_that_takes_over,
test:tests.rs::intervening_output_consumes_a_startup_interrupt,
test:tests.rs::a_new_submission_discards_a_startup_interrupt,
test:tests.rs::a_startup_interrupt_requires_an_uninterrupted_live_attachment,
test:tests.rs::a_reconnect_never_replays_a_startup_interrupt, test:tests.rs::an_interrupt_cannot_come_from_a_snapshot,
test:tests.rs::a_retired_surface_forgets_a_startup_interrupt,
test:tests.rs::a_held_escape_takes_back_one_prompt_per_press,
test:tests.rs::a_held_ctrl_c_clears_the_draft_and_interrupts_only_on_fresh_presses,
test:tests.rs::held_keys_still_copy_a_selection_and_close_the_menu,
test:tests.rs::an_idle_escape_in_an_empty_editor_still_closes_a_tooltip,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::ctrl_c_with_a_block_whose_first_line_is_empty_does_not_interrupt,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::copying_by_another_way_than_ctrl_c_never_interrupts

### R-Z072P: The first visible row of a reply

Omit ordinary blank lines at the start of each assistant reply as displayed, including while it grows. These are
unquoted prose lines outside tables and fenced code that are empty or contain only ASCII spaces after line layout.
Preserve interior and trailing blank lines and indentation. Put the reply mark and any age on the first retained row. A
reply with no retained row shows neither and still counts as a reply for grouping and turn completion.

enforced_by: test:transcript.rs::reply_padding_never_takes_the_mark_or_age,
test:transcript.rs::reply_padding_stops_at_the_first_retained_line,
test:transcript.rs::padding_alone_finishes_without_a_row, test:transcript.rs::padding_alone_separates_work_groups,
test:tests/tables.rs::a_table_after_reply_padding_counts_only_its_heading_until_the_first_value

### R-W4Y0S: Folds are the user's

Beyond R-P2FZ3 (a fold the user changes stays as they left it): the fold state lives in the transcript model keyed by
the tool call's ID, which names one call (R-5B6V2), or a thought's run-stable turn identity (turn number paired with
`TurnStarted`'s start timestamp) and its ordinal within that turn, and a snapshot's rebuild carries it over, so repeated
turn numbers across Restart stay distinct even after earlier runs and the Restart separator age out of a snapshot and
the defaults never undo a choice. In R-5B6V2's exception and accepted cases after lost output, where a call shows under
a new ID or two calls share one, a fold choice resets or carries over to the other call. A thought outside any turn (one
from before the first `TurnStarted`, or whose turn the bound cut away) is keyed by no turn at all, so it never shares a
key with a real turn's thought. Its number counts from where the history was cut or the load began. So, as an exception
to the carrying over above, a snapshot's rebuild drops the choices made on thoughts outside any turn, full-body
expansion included, in three cases: the view leaves out earlier output before or after it; the snapshot names another
run (R-6A50T), whose loaded conversation can be a different one; or the agent was still starting before the reattach,
since a load's replay replaces the transcript within the run (R-ZE9PQ). It also drops the choice on such a thought if
the snapshot holds too few thoughts outside any turn to have one with its number, as right after a `/clear` (R-BWGME),
which the run outlives. Only a thought that the new conversation has before its first turn, and before this viewer
attaches again, can still take the choice. A running turn whose `TurnStarted` a snapshot doesn't hold has its next live
thought numbered from the start again. So the rebuild also drops the choices on that turn's thoughts if its start is
missing from the snapshot or was missing from the snapshot before it, the work group's choice on them included. A start
that only the desktop's own trim dropped (R-9AFFA) moves no number and drops no choice. Otherwise a loaded history shown
whole keeps its choices for as long as the run lasts.

Key a recording's fold (R-MQKCY) by its attachment's host path. Every upload gets a path of its own (R-YWXPG), so the
choice holds across a rebuild. Two prompts that carry the same file open together.

Remember full-body expansion separately under the same drawer identity. Closing a drawer, updating its content or
rebuilding from a snapshot leaves that choice alone. Grouping is a layout of the flat items. Keep a manual group choice
by its members' stream IDs, independently of their drawer choices. A growing group keeps its choice, and even one
surviving member carries it through regrouping, a local trim or a snapshot cut. A merge never hides a manually opened
drawer or group. Split at conflicting choices. A group toggle acts on the clicked group even where R-5B6V2 allows a
shared ID. Across a snapshot, match repeated IDs from the newest end.

Keep a work group's choice (R-P2FZ3) the same way but in a store of its own, on every member: a call by its stream ID, a
thought by its key `(turn, started_at_ms, ordinal)`. The same call can be in a group of each level with opposite
choices, and closing the outer one must not touch the inner one. A member that joins takes the choice, and any surviving
member carries it through a trim and a snapshot's rebuild, including one that no longer holds the Restart separator
between two runs. A thought cut from its turn has no key that stays its own, so it neither gives nor takes a choice
across a snapshot. Two stretches that a cut or a vanished item brings together stay two groups if the user chose
differently for them. Which group the user is reading (R-Q76YA) is kept on its members too. Nothing here outlives the
view.

A reply line or attachment row opened to its full text (R-Z6HX9) has a fold of its own, keyed by its source text.
Identical lines open and close together. When the line grows it takes the new text's fold, closed by default. A tool
title follows its drawer and has no separate fold.

The row of a settled form (R-YC4WY) folds by the form's request ID together with when it was settled, since the ID alone
can come back for another question (R-FW5K0). The time only keeps two rows' folds apart. Which question an answer or a
settlement belongs to never depends on it (R-MG4R6). The row starts folded, and a snapshot's rebuild keeps the choice.

enforced_by: test:tests/questions.rs::an_opened_row_shows_all_that_was_asked_and_sent,
test:transcript/work.rs::a_choice_follows_the_work_that_is_left,
test:transcript/work.rs::a_reused_id_keeps_each_groups_own_choice_across_a_cut,
test:transcript/work.rs::opposite_choices_keep_neighbours_apart,
test:transcript/work.rs::only_calls_and_thoughts_can_be_matched_again,
test:tests/work.rs::choices_made_during_the_retry_outlast_the_turn_a_reattach_and_the_outer_row,
test:tests.rs::a_drawer_the_user_folded_stays_folded_when_its_call_finishes,
test:transcript.rs::recordings_keep_their_folds_and_scroll_anchors,
test:transcript.rs::a_link_line_stays_open_across_replay_until_it_grows,
test:transcript.rs::a_late_finish_respects_conflicting_group_and_individual_folds,
test:transcript.rs::a_reused_id_does_not_toggle_another_group,
test:transcript.rs::appended_members_remember_their_group_across_a_snapshot_cut,
test:transcript.rs::a_full_thought_stays_full_across_growth_and_replay,
test:tests.rs::distinct_calls_fold_apart_and_a_reported_again_call_folds_as_one,
test:transcript.rs::a_manual_choice_outlasts_a_commands_completion_and_a_reattach,
test:transcript.rs::a_snapshot_rebuilds_the_transcript_and_keeps_the_users_folds,
test:transcript.rs::a_thought_cut_from_its_turn_never_takes_a_real_turns_key,
test:transcript.rs::a_refusal_inside_a_thought_moves_no_later_choice,
test:transcript.rs::a_choice_goes_when_the_start_of_its_turn_is_cut,
test:transcript.rs::a_choice_in_a_loaded_history_stays_only_while_its_beginning_does,
test:transcript.rs::a_start_only_the_trim_dropped_keeps_the_choices,
test:transcript/work.rs::a_choice_does_not_follow_thoughts_numbered_from_a_cut,
test:transcript.rs::a_thought_fold_survives_a_rebuild_after_a_restart_reuses_its_turn_number,
test:transcript.rs::a_finish_without_its_start_leaves_the_next_thought_without_a_turn,
test:transcript.rs::a_click_flips_the_drawer_it_lands_on_under_a_reused_id

### R-Q76YA: Following the newest rows

A transcript shorter than its viewport stands at the bottom, right above the prompt. The scroller holds one in-flow
column: a leading spacer that starts from nothing and grows (a zero basis, `flex_1`), then the experimental notice, the
connecting text, the rows and the local sending rows as one block that never shrinks. So the gap is `max(0, V - H)`, the
padding counted in H. At equality it is gone, and overflowing content starts at offset zero, where scrolling reaches all
of it. Never align the content to the end instead: that puts the overflow above offset zero, out of reach. The gap is no
row. It holds no text, a press in it selects nothing, and it never counts as output. There is no reversed list, no
second scroller and no animation, and whatever changes V or H (wrapping, a fold, the zoom, the prompt area's height, a
new snapshot) changes the gap in the same layout pass.

`Geometry::read` takes the drawn rows' heights and the first one's place, from the origin of the viewport, after that
layout and before the scroller prepaints. The other rows are placed by their heights (R-9AFFA), drawn or not, so all
places include the gap once, and everything that asks where a row is (the reader's anchor, pinned headings, selection)
uses those. The offset is recorded after GPUI's clamp. A gap that grows or shrinks moves every row without a scroll,
which ends a press under way (R-NFHM0).

Following is an explicit state, not a reading of the scroll position. Reaching the bottom sets it (a wheel or the scroll
keys stopping within a 2 px rounding allowance of it, End), and so do the pill, sending a prompt and sending `/clear`
(whether or not the supervisor then refuses the clear); so does finding the offset exactly at the bottom, where a fold
or a resize clamps a reader who was just above it, since they then see the newest row. Any upward scroll the user makes
clears it, however small, so a gentle scroll up is never snapped back. The user's scrolling is told from the frame's own
by comparing the offset at each draw with where the last frame left it, recorded after GPUI's clamp and scroll to the
bottom, so a fold's clamp, a resize or a trim never reads as the user scrolling. The offset compared is clamped to the
top first: GPUI's wheel handler leaves a turn unclamped until the next layout, so an upward wheel over a transcript too
short to scroll would otherwise read as a scroll up though nothing moved. While following, the transcript is scrolled to
its bottom on every frame, not only when rows are added, so a streaming reply that grows its last row by wrapping stays
in view; otherwise output never moves the reader.

Opening a work group clears it too. The user opened the work to read it, and following would scroll it away with the
next output. The clicked header stays at its pixel inset where the transcript is tall enough. While everything still
fits, the transcript stays at the bottom, so what opens and what arrives lift the header. The first row that doesn't fit
leaves the offset at zero, as near to the header's old place as the scroll bounds permit, and from there the header
stays where it is. From the opening on the model knows which group is being read, by its members and any that join them
(`Transcript::inspecting`), and for as long being found exactly at the bottom sets nothing: the open work can end there,
or the whole transcript can fit. Only going to the newest rows resumes following: End on the transcript's or a table's
stop, the pill, sending, `/clear`, or a scroll down that reaches the bottom. The group stays open then. The editor's End
stays the editor's. Closing the group, or losing its last member to a trim or a snapshot, ends the reading, and the rule
for the exact bottom applies again. Rows that arrive below work the user is reading are new unless they are in sight,
which only the finished layout can say, so the pill waits a frame for it.

The pill counts the rows appended since the reader left the bottom: the model's rows plus the rows its trims dropped
(`Transcript::trimmed_rows`), less the marker and the net rows fold changes added (`Transcript::fold_rows`), against
that count when the bottom was last seen. Leave out a delimiter that is still arriving, since its row goes away once it
completes a table (R-PW8TS). Count the change in visual rows across the whole affected stretch. A single finish can open
a drawer or join two groups, and one item that arrives or goes can divide work or bring it together. A header that
counts another call, settles on the turn's time or loses it is the same row. Include every drawer for that call
(R-5B6V2), changes to group folds and body expansion, startup notices hidden on ready (R-20EX4), and a `Turn complete`
that comes with a turn's end or goes because a prompt follows it (R-F20D9). None is new output. Count a change of
default on live finish only once, never again when a snapshot replays it.

Keep the last layout's row positions per item in `SinceDraw`, tracking the outer and the inner group heading separately
from the member's own rows. These are row numbers. Where such a row was on screen comes from `Geometry`, for one that
was not drawn as well. When a collapse takes the reader's row away, the innermost heading that still stands for it takes
its place, no higher than the top of the view. Keep the first surviving row at or below the top of the viewport at its
previous pixel offset, allowing for a new trim marker. A trim, fold, regrouping, full-body toggle or change in a tool's
row count must preserve that row even in the frame that hides startup notices above it.

When rows get another height, because the pane's width, the text size or a table's columns changed, keep the first
surviving readable logical row below any pinned heading at its pixel inset where possible. Count logical rows within a
reply separately. Reclassification, delimiter removal, wrapping and sticking are not new output. Panning never sets
following.

Accepted gap on the move to ready: a snapshot rebuild has no matching layout to adjust, so a reattach whose snapshot
first reports ready can move the reader's rows by the hidden notices' height.

A snapshot's rebuild counts its rows afresh, and a reattach's snapshot can bring back rows a trim dropped, which the
trimmed count already holds. So the count is rebased as the snapshot is applied, not at the next draw: the rows counted
as new just before the snapshot are still counted after it. The view goes on receiving output while it is not drawn (a
shell tab or another session in front), and a snapshot can share a delivery with the output before it, so a rebase at
the draw would drop whatever arrived since the last one. Accepted gap: rows that arrive while detached and come back in
the snapshot cannot be told from the rest of it, so they go uncounted.

A form's row (R-YC4WY) counts as one new row. The call it came from can leave its own row at the same moment or later,
when it completes with nothing to say, on its own or out of a group. That change of layout counts as nothing and keeps
the reader's row in place, as a regrouping does.

enforced_by: test:tests/bottom.rs::a_short_conversation_stands_on_the_prompt_until_it_fills_the_pane,
test:tests/bottom.rs::a_short_conversation_stays_on_the_prompt_through_resizes,
test:tests/bottom.rs::folding_a_long_output_brings_the_conversation_back_to_the_prompt,
test:tests/bottom.rs::open_work_is_held_from_the_moment_the_pane_is_full,
test:tests/bottom.rs::a_shorter_snapshot_comes_up_on_the_prompt,
test:tests/bottom.rs::the_space_above_a_short_conversation_selects_nothing,
test:tests/bottom.rs::a_table_stands_on_the_prompt_and_pins_its_heading_once_the_pane_is_full,
test:tests/questions.rs::leaving_the_call_out_counts_as_no_new_line,
test:tests/work.rs::opening_work_stops_following_until_the_user_goes_to_the_newest_rows,
test:tests/work.rs::end_in_the_editor_leaves_the_reader_in_the_work,
test:tests/work.rs::closing_or_losing_the_work_brings_back_the_bottom_rule,
test:transcript/work.rs::work_is_read_for_as_long_as_any_of_it_is_left,
test:tests/work.rs::output_in_sight_below_open_work_is_not_new,
test:transcript/work.rs::a_closing_group_leaves_its_heading_in_the_readers_place,
test:transcript/work.rs::neighbours_that_agree_become_one_group_with_one_exploration,
test:transcript/work.rs::clicks_at_both_levels_never_count_as_output,
test:transcript/work.rs::a_prompt_takes_the_row_of_an_empty_turn_right_before_it,
test:transcript.rs::turn_boundaries_only_draw_an_empty_or_an_exceptional_end,
test:tests.rs::a_reader_scrolled_up_stays_put_and_the_pill_counts_what_arrived,
test:tests.rs::a_ready_frame_expansion_preserves_the_reader_and_count,
test:tests.rs::ready_regrouping_and_a_partial_group_trim_keep_the_reader_in_place,
test:tests.rs::a_row_growing_at_the_bottom_stays_in_view, test:tests.rs::a_one_pixel_scroll_up_stops_following,
test:tests.rs::a_trim_keeps_a_scrolled_up_readers_rows_and_counts_only_new_ones,
test:tests.rs::an_upward_wheel_over_a_short_transcript_keeps_following,
test:tests.rs::opening_a_drawer_above_a_scrolled_up_reader_is_not_new_output,
test:tests.rs::reads_joining_as_one_finishes_leave_the_pill_counting_what_arrives,
test:tests.rs::a_command_opening_above_a_scrolled_up_reader_moves_and_counts_nothing,
test:transcript.rs::a_late_refusal_opens_a_folded_command_without_new_output,
test:tests.rs::a_reattach_after_a_trim_keeps_the_pill_count,
test:tests.rs::a_fold_at_the_bottom_while_following_keeps_following,
test:tests.rs::a_clamp_to_the_exact_bottom_resumes_following,
test:tests.rs::a_resize_that_clamps_a_reader_onto_the_bottom_resumes_following,
test:tests.rs::output_just_before_a_reattachs_snapshot_is_still_counted,
test:tests.rs::an_ordinary_reattach_keeps_a_scrolled_up_reader_where_they_were,
test:tests.rs::output_while_the_view_is_not_drawn_is_counted_across_a_reattach,
test:tests.rs::a_shorter_ready_snapshot_keeps_a_scrolled_up_readers_count,
test:tests.rs::live_output_after_a_shorter_ready_snapshot_counts_at_once,
test:tests.rs::distinct_calls_fold_apart_and_a_reported_again_call_folds_as_one,
test:tests.rs::hiding_startup_notices_above_a_reader_keeps_their_place,
test:tests.rs::ready_and_a_trim_in_one_frame_keep_a_scrolled_up_readers_rows,
test:transcript.rs::fold_changes_are_counted_apart_from_new_rows,
test:transcript.rs::a_phase_change_that_hides_startup_notices_is_no_new_output,
test:tests/tables.rs::panning_does_not_follow_new_output,
test:tests/tables.rs::a_table_forms_when_its_delimiter_completes, test:tests/tables.rs::a_reattach_counts_no_delimiter,
test:tests/tables.rs::a_table_that_rewraps_keeps_the_readers_place,
test:tests/tables.rs::a_heading_that_comes_into_view_covers_no_row,
test:tests/tables.rs::redraws_move_nothing_while_a_heading_is_pushed_out,
test:tests/reach.rs::leaving_out_rows_shows_in_nothing, test:tests/reach.rs::a_much_wider_pane_shows_no_blank_space

### R-9AFFA: The bounded model and the row cache

The supervisor bounds its own transcript (R-6A50T's snapshot carries `earlier_omitted`), but a live view appends for as
long as it stays attached, so the GUI's model has its own bound: at most 8192 items and 2 MiB of item text. Past either,
it drops items from the front until it is under three quarters of both (the newest item stays whatever its size, and so
does the newest one that isn't a refusal of this viewer's input, since a reply or thought can go on above such a
refusal, R-F20D9) and marks the cut above the first row as a cut snapshot does (`earlier_omitted`). Compare the grouped
layout before and after the cut for `trimmed_rows`, removing the dropped items' positions from `SinceDraw` (R-Q76YA).
Count neither kept startup notices nor an outer or inner group row that still stands for surviving members as lost.
Carry both folds by the surviving members and drop the choices of the ones that went (R-W4Y0S). The slack keeps trims
rare: trimming only to the budget would cut again on every later delta once a long session reached it, moving the rows
under a reader and every row's index.

While startup output shows (R-20EX4), a trim keeps the current run's checkout-preparation notices however old, up to the
supervisor's own bound on those it keeps ahead of a longer transcript (64 notices, 128 KiB), and drops the oldest of the
other items instead. A viewer attached when a `session/load` replay begins gets a snapshot holding only those notices,
the replay then arrives live, and a start that fails after it arrives as a live phase change with no new snapshot, so
the model's trim is the one bound that could otherwise lose what says why the start failed. The notices are all after
the last Restart separator, so no separator goes while an earlier run's notice above it stays. Accepted gap: the cut's
marker stays above the first row, a trim's as a snapshot's (R-6A50T puts the notices ahead of a starting or failed
snapshot's newest events), so it stands above the kept notices while what went lies below them.

The bound is the history's alone. A waiting permission request is no item: the model keeps it whole beside the items
from its arrival until the supervisor resolves it or a snapshot that omits it arrives, and the ask bar draws and answers
it from that copy only (R-N40W8, R-2G0T3). So output that trims away the call a request is about, before the bar first
draws the request or while it shows it, changes neither what the bar shows nor what an answer approves, and does not
restart the bar's guard (R-K1HWE). Nor does a drawer from before a Restart's separator under the ID the request names:
the bar shows the request's own paths and body, never an earlier run's, and the earlier run's drawer keeps its own. The
request's resolution releases the model's copy, the record kept to name its answer and the bar's drawing of it as the
resolution is applied, whether or not the surface is drawn then, so nothing of the request outlives its resolution but
its one record line among the bounded items and, after a rejection, the fact that its call was refused (R-F20D9), which
goes once neither the call nor that line is retained.

Laying out rows, building their host sentences and finding their links is the costly part of a frame. So a closed work
group lays out nothing but its header, and working out which items belong to which group takes one pass over the
retained items per change, not one per call or per frame. Every fold and every event except a live metadata replacement
bumps the row generation. Reuse sentences and link targets for unchanged entries at the same index. A completed
delimiter can also change the preceding row. Panning redraws without rebuilding row content. Keep sparse rows sparse and
retire horizontal and sizing state with its table occurrence. The selection is dropped when one of its rows changes, or
a row above it, since its indices could then name other rows. A work group's header above it is the exception: it
changes with every call the agent makes, moves nothing, and the user may be copying from that very work.

What a table's rows say about its columns (R-PW8TS) is kept per table in `Sizes`. Measure each complete row once, at
most 4,096 bytes of a cell, and keep only the widths of the pieces its lines can break into, never a `ShapedLine`. Keep
nothing for cells a row leaves out. Drop all of it with the table's `TableId`, which no replaced or evicted reply shares
with a later one, and measure again when the text size changes. A draw with no new row, state or width for a table
neither measures nor compares anything, clock and spinner ticks included. While a table is arriving, go through at most
128 of its rows and 64 KiB of its text again to compare other columns. In a longer one, compare only widths that were
counted all along, else let columns grow into unused room, and leave the rest to the one full comparison when it is
complete.

A work group's header is made from later items than its first member: a late failure, the turn's end, a cut. Compare the
whole derived header, with its counts, failures, marks and frozen time, so that any change to it is a changed row and
drops a selection that covers it. Only a reply's age is left out of the comparison, since later lines can update it
without changing the first line the user selected.

Keep the timing metadata on the stable row. Format ages and elapsed times at draw time outside `RowCache`. A clock tick
redraws the visible values without bumping `Transcript::generation`, changing row identity or clearing selection.

Where every row is follows from the rows' heights, and those are kept from frame to frame (`Geometry`) so that it can be
told without laying a row out. A height is measured once and holds until something it depends on changes: what the row
says or how it is folded, whether it ends a prompt's band, the pane's width, the text size, the display's scale, the
columns or the indentation of its table, or the number of characters in the time beside it. Panning, a selection, a
hover, a pulse and a tick that changes no such number measure nothing. Keep heights as whole numbers of the display's
own pixels, which is how GPUI lays rows out, so that adding them up drifts at no display scale. The gap above a short
transcript (R-Q76YA) is part of every place, once. Keep nothing of a finished frame's layout, no GPUI `LayoutId` in
particular. In debug builds every row that is drawn checks its height and its place.

A model change keeps the heights of the rows at the beginning and at the end that are the same rows saying the same, and
measures those in between. That also goes for a trim, a replacing snapshot and `/clear`, which usually leave neither end
as it was, except that the line saying that earlier transcript isn't shown can keep its height. Nothing looks for other
rows that stayed. A view that is made again starts without any height. A height never passes to another row with the
same text, index or length.

A row is left out of a frame when it is out of reach, prose and a table's body alike. A table's tools, heading and
scrollbar are always drawn, and no other row has a Tab stop, so every one is there in its place (R-7Q1B1). One element
with the exact height of the rows it stands for takes their place. It draws nothing, has no meaning to a screen reader
and takes no pointer event. Leave a row out only if its height is known. That makes the first frame of a snapshot, and
one after a new text size, display scale or column width, draw every row it has no height for. Only the first frame of a
pane with another width goes by the old width's heights, and only for rows out of view (below).

Choose the rows before the layout, from the one place the frame holds still: the end while following, else the reader's
row and its inset (R-Q76YA). Everything that moves the transcript (the wheel, the scroll keys, End, a focus reveal) sets
the offset before that, so a jump is drawn whole in its own frame (R-6A4K7). Go on for one view's height beyond the view
in both directions, by its height in the last frame. Draw at least enough rows to fill the window if each were one line
high. That is for a pane that got higher or wider, which only the layout finds out: more rows can be in view then, and
every row can be lower. The frame of another width wraps the drawn rows to it (a table's columns follow in the next
one), so no blank space is in view. The space for the others, and with it how far the transcript can be scrolled, still
has the old width's heights. That frame asks for one more, which measures the rest.

Draw every row while assistive technology is active, since in GPUI only what is drawn can be read (R-PW8TS, R-R6TZG).
Ask `window.is_a11y_active()` on every frame, never whether it is merely enabled. Draw every row for a driver of the
window as well, which looks for elements by name out of view too. Both take effect in the frame that follows the change.
Tests can choose to draw every row or to leave rows out for a driver, to compare the two. The app can't.

Which times are about to get another number of characters is kept by when they will (`Clocks`), and so is whether the
view needs the ages' clock, the one-second clock or neither (R-S3PJN). While the model stays the same, a frame on which
nothing is due goes through no timed row for either. Read all of them again after a model change, when the wall clock
was set back, and when the stream comes or goes, since work still open shows no time without one. When a time changes
next is said beside the function that formats it, so the two can't disagree.

A waiting form (R-YC4WY) is no item either. The model keeps each one whole, in the order they came, until it is settled
or a snapshot leaves it out. The settled form's row is an ordinary item and goes with a trim as any other does.

enforced_by: test:tests/questions.rs::history_never_brings_a_form_back,
test:transcript.rs::the_model_drops_its_oldest_items_past_its_bounds_and_says_so,
test:transcript.rs::a_trim_keeps_the_reply_above_a_refusal,
test:transcript/work.rs::a_cut_through_a_group_counts_only_what_left,
test:transcript/work.rs::a_group_folds_to_one_row_and_opens_to_its_drawers,
test:tests/work.rs::a_late_failure_changes_the_heading_and_drops_its_selection,
test:tests.rs::a_clock_tick_preserves_the_selection_and_copy_uses_the_displayed_times,
test:tests.rs::ready_regrouping_and_a_partial_group_trim_keep_the_reader_in_place,
test:transcript.rs::a_trim_keeps_the_current_runs_startup_notices_while_they_show,
test:tests.rs::a_selection_goes_when_the_rows_above_it_change,
test:tests.rs::a_waiting_request_keeps_its_whole_action_past_the_item_bound,
test:tests.rs::a_waiting_request_keeps_its_whole_action_past_the_byte_bound,
test:transcript.rs::a_resolution_releases_its_requests_record,
test:transcript.rs::a_new_runs_request_shows_none_of_an_earlier_runs_call_under_its_id,
test:tests.rs::a_resolution_in_the_background_releases_the_bars_drawing,
test:transcript.rs::a_trim_forgets_the_thought_counts_of_the_turns_it_drops,
test:transcript.rs::a_trim_keeps_the_choice_about_a_call_that_is_reported_again,
test:transcript.rs::a_trim_forgets_a_refusal_once_nothing_holds_it,
test:tests/tables.rs::a_redraw_leaves_the_columns_alone, test:tests/tables.rs::only_what_a_row_says_sizes_its_columns,
test:columns.rs::a_long_table_defers_what_it_cannot_weigh, test:columns.rs::huge_cells_are_not_gone_through_again,
test:columns.rs::a_complete_table_does_not_depend_on_how_it_arrived, test:tests/geometry.rs::a_height_is_measured_once,
test:tests/geometry.rs::a_new_width_size_or_scale_measures_every_row,
test:tests/geometry.rs::moved_columns_measure_their_own_table, test:tests/geometry.rs::a_fold_measures_what_it_shows,
test:tests/geometry.rs::an_open_destination_measures_its_row,
test:tests/geometry.rs::a_time_is_measured_again_when_it_gets_wider,
test:tests/geometry.rs::a_clock_set_back_makes_times_narrower,
test:tests/geometry.rs::nothing_is_left_of_rows_that_were_replaced,
test:crates/gui/farhelm-gui/src/session_list/age.rs::an_age_keeps_its_width_until_it_is_said_to_change,
test:crates/gui/farhelm-gui/src/components/tests/clock.rs::a_clock_keeps_its_width_until_it_is_said_to_change,
test:tests/reach.rs::a_frame_builds_the_table_rows_in_reach, test:tests/reach.rs::leaving_out_rows_shows_in_nothing,
test:tests/reach.rs::a_jump_draws_what_it_goes_to_at_once, test:tests/reach.rs::a_frame_builds_the_prose_rows_in_reach,
review

### R-40VYY: Focus goes on to the editor

The surface's own handle is what the session view makes home, as an attached terminal's is, and focus that lands on it
is handed to the editor through `focus::focus_control`, which leaves focus alone while a dialog holds it. An inert
surface tracks no handle and draws no editor, so it keeps none. An ended, failed or lost one draws a status line in the
editor's place, so home focus goes to the transcript's scroll stop instead (so scroll keys read the transcript at once
rather than focus resting on an editor it does not draw, R-8GH0R). Any kept or newly landed removable attachment chip
buttons remain Tab-reachable beside the closed status line while the surface is not inert (never while inert), and
removing a focused chip recovers focus cleanly (R-8GH0R, R-S0XCJ).

While a form is open and taken up (R-YC4WY), no editor is drawn and home focus goes to the part of the form its keys act
on: the options, the text field of a step without options, or the review's Submit. When the form goes, whoever settled
it, focus that was in it goes back to the editor. Minimize does the same. A form that only opened by itself leaves the
editor focused, so home is still the editor.

enforced_by: test:tests/questions.rs::a_question_is_answered_in_the_editors_place,
test:tests/questions.rs::the_next_form_follows_the_one_just_answered,
test:tests.rs::a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends,
test:tests.rs::a_failed_setup_replaces_the_editor_and_drops_the_waiting_prompts,
test:tests.rs::a_file_finishing_after_a_failed_setup_shows_a_removable_chip_beside_the_failed_line,
test:tests.rs::a_closed_surfaces_chips_are_hidden_while_it_is_inert, review

### R-7Q1B1: Keyboard scrolling

Permission details and the upload strip have no focusable content. Keep the named Transcript stop even with controls
inside. In forward Tab order put table controls in reading order before Transcript, with a named stop for each
overflowing table (R-2ZY9Q) and a Copy table button for each complete table. Reveal keyboard focus clear of sticky
content. Return to Transcript if the focused table control disappears and the surface still owns focus. Omit these stops
and controls while inert. "Permission details" scrolls the title and details together, leaving the answers in place.
That way the user can read the whole request before answering, even when the editor and its warnings leave room for only
part of it.

When shrinking the details still leaves too many answers to fit, the buttons scroll in their own region
(`focus::scroll_region` with `scroll_from_controls`). Start a new request at the top. Tab and Shift+Tab reveal the
focused button (R-4XB1H). Page Up, Page Down, Home and End scroll from it, without another stop (R-4QMTF, R-HHRNV). Keep
those buttons focusable for scrolling on a non-inert surface even while an answer is in flight, with a second answer
disabled. With focus in the editor, Up and Down scroll to the highlighted option. A key targeting an option even partly
out of view scrolls to it without answering. Neither a click nor a key can answer until the whole option has been
presented in view (R-K1HWE).

The upload strip keeps to two lines' room between the transcript and the prompt area and scrolls past it. Its stop is
named by every line it holds, under the status role rather than the region role other scroll stops take (R-2ZY9Q's
exception). Each failure line is a polite live label of its own, so a new failure is announced; the `Attaching …` line
is not. The strip is a stop whenever it is drawn on a surface that is not inert, short content included, as the
permission details are: whether it overflows is known only after layout, and a stop that came and went with the wrapping
of its lines would move the Tab order under the user. Like the permission details, a press on it takes focus from the
editor. Each line added scrolls it to its end, so the newest failure is in view when it arrives (R-EDBS2), even if the
user had scrolled the strip back up, and even though that scrolls the `Attaching …` line, drawn first, out of view once
the failures fill the slot; the older lines and that one stay one scroll key away and in the stop's name. While its
lines overflow, a thumb at its right edge shows that there is more and where the visible part sits. An inert surface
draws it as the same status without a stop (R-40VYY).

GPUI orders tab stops as they are drawn. From the prompt editor, Shift+Tab (repeated as needed) passes any attachment
and permission buttons in the tab order, then the "Permission details" stop when a request is pending, the voice
indicator's controls while it shows, and the upload strip's stop while it shows, before reaching "Transcript". This
works even with the slash-command menu open. Plain Tab from the editor then completes the highlighted row (R-Y35VV,
R-51AQN). With the menu closed it goes on to whatever the window draws next.

The surface's own focus handle is the programmatic home that R-40VYY hands on to the editor. Making it a tab stop would
hand Shift+Tab straight back to the editor and trap it there.

From the editor, Shift+PageUp and Shift+PageDown scroll the transcript as they scroll a terminal's scrollback, so a
keyboard user can read back without leaving the prompt. Drawer folds, work-group headers, the exploration group headers
inside them, the `… N more lines` expansion and collapse controls and the lines a link label or shortened path opens are
click-only, with hover help. Making each a tab stop could put hundreds of stops between the editor and the rest of the
window.

The scrolling part of an open form (R-YC4WY) is a stop named "Question" or "Review answers". Its options are not stops
of their own: the arrows move among them, as in a list, so a long list isn't a long walk. Its steps, text field, `Edit`
and the buttons under it are. Page Up, Page Down, Home and End scroll it from any of them, except the keys a text field
uses itself (R-4QMTF). It never takes more than 84 percent of what the prompt strip leaves of the pane, and its buttons
and what is wrong stay below the part that scrolls. The transcript is still reached with Shift+Tab.

enforced_by: test:tests/questions.rs::the_buttons_stay_in_view_whatever_the_form_holds,
test:tests/questions.rs::a_text_box_that_takes_focus_is_in_view,
test:tests/questions.rs::a_held_space_leaves_the_options_where_they_are,
test:tests/questions.rs::the_page_keys_scroll_the_form_from_its_controls,
test:tests.rs::tab_reaches_the_transcript_and_the_scroll_keys_scroll_it,
test:tests/strip.rs::the_strip_adds_no_tab_stops,
test:tests.rs::ask_arrows_reveal_the_pick_and_enter_checks_it_after_reconnect_and_resize,
test:tests.rs::focused_ask_buttons_reveal_before_answering_and_stay_scrollable_while_busy,
test:tests.rs::an_overflowing_upload_strip_is_a_named_tab_stop_the_scroll_keys_scroll,
test:tests.rs::a_new_upload_failure_scrolls_into_view_in_a_full_strip,
test:tests.rs::the_upload_strip_is_no_tab_stop_while_the_view_is_inert,
test:tests.rs::shift_tab_passes_the_permission_details_and_the_upload_strip_on_its_way_to_the_transcript,
test:tests.rs::shift_tab_passes_recording_controls_before_the_upload_strip,
test:tests.rs::the_ask_bar_shows_the_whole_call_it_asks_about,
test:tests.rs::a_reader_scrolled_up_stays_put_and_the_pill_counts_what_arrived,
test:tests.rs::tab_completes_the_open_menus_row_and_shift_tab_still_reaches_the_transcript,
test:tests/tables.rs::the_keyboard_reaches_and_pans_a_wide_table,
test:tests/tables.rs::reaching_a_table_from_the_editor_keeps_the_readers_place,
test:tests/tables.rs::focus_returns_to_the_transcript_when_a_table_fits,
test:tests/tables.rs::an_inert_table_has_no_controls, test:tests/reach.rs::leaving_out_rows_shows_in_nothing

### R-51AQN: The slash-command menu's lifecycle

A voice preamble placed in an empty editor has the same protection as a restored prompt, including before its first
submission (R-27FD6).

The menu is a never-focus popover (R-RWZ0K) of option rows, so the editor keeps focus. Unlike a focus-taking menu, it
stays open when Escape cancels voice dictation (R-Y35VV). The half-second guard then applies (R-REG31). A pointer over a
row only shades it for clicking: hover never moves the highlight that Enter and Tab act on, so a pointer resting over
the menu cannot redirect Enter (R-9GM3R). A click on a row keeps focus in the editor (R-1A6DV), or brings it back
through `focus::focus_control` when it is elsewhere, as after Shift+Tab, which moves it to the transcript and leaves the
menu open (R-7Q1B1, R-J71VR), and runs that row only if the same menu stays open, with the same row under the pointer
and the draft unchanged, over the transcript of the same attachment (R-G9KB0), from press through release: closing the
menu or editing the draft in between, Undo included, the surface going inert or out of view (behind a shell tab, or with
another session shown) even if it is back before the menu closes, or another attachment's snapshot replacing the
transcript the row was drawn over, cancels the press. The frame pressed must also be on screen (R-TS3VJ, as far as that
signal tells): the frame last shown and every one drawn since must have had the same rows in the same places for the
same draft, scroll and the menu's own position included, none may have hidden the menu for want of room, and the
conversation of the attachment the click would act on must have been on screen uncovered, by the same check as
`/clear`'s below; a frame drawn under the reconnect card does not count. Otherwise the press cancels the click, so a row
that moved, a menu that was hidden, or one over a reconnect's transcript never runs before the screen shows it there,
such as Farhelm's `/clear` moved under the pointer by a withdrawal, or drawn for a key over a conversation the user has
not seen yet. A press also runs nothing until the menu has been shown in its place for the 400 ms of R-N40W8's guard
after its lower edge has moved. What stands above the editor can move it, such as the activity line that comes and goes
with a turn or a reconnect (R-F20D9), a request, a warning or the draft's chips. So can a new pane or text size, a
prompt strip that changes its shape, and typing that wraps the draft onto another row. The user may have been aiming at
the row that stood there. The wheel, the agent's own changes to its rows and typing that leaves the draft's height alone
start no such wait. It opens above one element holding the activity line, the ask bar and the editor, capped to the room
above it (R-JARBF), so it never covers a waiting request's details or options (R-N40W8), not even in the frame where a
request's arrival raises the ask bar. Where not one row fits it is not drawn. Enter, Tab and the arrows then treat it as
closed, except that Enter refuses a hidden agent `/clear` pick and never runs Farhelm's `/clear` in place of another
hidden pick (a recalled or put-back prompt's own name aside, which Enter sends as that prompt). Escape that reaches the
editor closes it as it would a drawn menu. It closes when the editor goes (an inert, failed, lost or ended surface, or
one kept attached out of view while another session is shown, R-CZFGC) or on an outside press (R-RWZ0K, such as clicking
another session or shell tab). Neither automatic closure nor an outside press is a dismissal by the user; only explicit
Escape dismisses the pick. If a pick was lost (the row the menu showed highlighted, the user's arrow pick or the
default), require a fresh choice before acting on a conflicting command, the cases the refusal below covers for a hidden
pick, and leave the draft and chips alone; a lost pick that is the command an intact completed agent command or recalled
prompt sends is no conflict, and Enter sends it. An edit is that fresh choice. The lost pick is kept with the draft when
the view is made again (R-F8PMQ), as a completed agent command is.

It opens only on the user's own edit that leaves a one-line draft starting with `/`, with that edit's mark (R-35JH4). A
restored draft (R-F8PMQ), a prompt put back after a reattach or a retraction and a history walk are not edits and never
open it; the view's own changes (a completion, a command run) may close it, never open it; Ctrl+C's clear and a history
walk close it. The walk closes even a menu hidden for lack of room, keeping its pick with the set-aside draft (R-F8PMQ).
Its rows are read from the draft at every draw, so the command list and a value command's choices are one menu that
changes in place, never a popover opened from another (R-9B0KF). Up to 512 advertised entries draw at a computed width
(R-44AXK). An advertised command named as a built-in is listed as the agent's own row after the built-ins, so the
built-in is the default highlight on the typed name and Enter on it runs the built-in, menu open or closed, whatever the
agent's row says or where the agent lists it; the agent's row runs only when picked explicitly (an arrow, a click, Tab,
or a recalled prompt, below). Each command row shows whose it is: Farhelm's mark or the session's harness mark before
its words, both from the harness map (`crate::harness`, R-48XTJ), a pill naming Farhelm or the harness (while the
session's row is not listed yet, a plain "Agent" with the Terminal mark, which claims no harness) in a slot of its own
after the words, which the cut of a long description never reaches, and an accessible name opening with the same name
("Farhelm command: …"), app words put before the row's host sentence, never into it (R-N9C6S). A quiet section header,
which is no row and takes no highlight, heads each origin's run. Both marks turn to the fill's ink on the highlighted
row (R-AVK7G), the harness mark keeping its identity color elsewhere (R-KZ1EX), and the pill is one neutral treatment
for both origins, never a warning's. A value command's choices have no origin and draw neither. The headers are children
of the list, so scrolling to a row and the rows a frame counts in view go by the row's place among the list's children,
never its index among the rows.

While it is open, Up and Down move its highlight over the rows last shown for the draft (on screen, not merely drawn,
R-TS3VJ, as far as that signal tells: a frame whose rows the agent changed, or whose transcript a reconnect replaced,
before its callback is not counted, so an older shown frame's rows stand and a pick withdrawn in that frame stays
unseen; with none shown yet for it, the rows drawn now), by their identity and from the highlight shown there, before
the prompt history sees them. A row the agent added since is skipped until a frame shows it; a row it withdrew since is
still stepped onto, so an arrow never wraps or slides onto a command the user was not shown there, such as Farhelm's
`/clear`. An arrow's pick the agent withdraws before a shown frame has drawn it highlighted, whether it was gone when
the arrow reached it or went just after, is one Enter refuses whatever the draft reads as (a recalled or put-back
prompt's own row aside, below), keeping the draft and chips and asking the user to choose again, until a frame drawn
after the refusal and shown draws the row highlighted (the agent listing it is not enough, R-TS3VJ, and Tab meanwhile
completes nothing; a later withdrawal is then an ordinary one), another row is chosen, the draft is edited or the menu
closes; a close that loses it leaves a lost pick like any other. Plain Tab completes the highlighted row with the caret
after it, in the agent's parts' escaped spelling, and Enter or a click runs it. Enter or Tab on an automatic highlight
(the default, which no arrow, Tab onto an agent command or a choice, or comeback of a submitted prompt chose; Tab onto a
built-in keeps no pick) requires that row to be wholly visible in the list's viewport, both in the frame last shown for
the draft, which must also have drawn it highlighted, so a default that moved since is refused rather than run or
completed in place of the one seen (R-2TZ5M; R-TS3VJ, as far as that signal tells: a frame whose list the wheel moved
before its callback only narrows the rows counted in view; with none shown yet for it, the one drawn for the key alone
decides, R-5NHH8) and in the one drawn for the key, since the wheel scrolls the list without moving the highlight;
otherwise the key scrolls the row into view and leaves the draft and chips alone (R-G9KB0), Tab keeping focus in the
editor. Tab is held to this because an Enter in the same frame acts on what it completed, which the screen never showed.
A default that moved since that shown frame (the frame drew another row highlighted, as when the agent replaces or
reorders its commands or moves a value command's current choice before the next frame is presented) is refused, keeping
the draft and chips, with the note asking the user to choose again, until they edit the draft, choose another row or
dismiss the menu, the menu closes or is hidden for want of room, or the default is again the row they saw (or again no
row, if they saw none) and a frame drawn after the refusal and shown draws it so (R-TS3VJ); Enter or Tab once such a
frame draws the default, new or restored, highlighted in view acts on it, ending the note whether that runs or completes
it or is refused for another reason. If no row is left to highlight, Enter reads the typed text only once such a frame
shows the menu empty. A frame drawn before the refusal neither ends it nor lets Enter or Tab act, even if it drew the
restored default highlighted. A default merely out of view is scrolled into view without a note. The menu keeps its
highlight scrolled into view as it moves or the draft changes, a menu just opened included. An explicit choice runs, and
Tab completes it, out of view (for Enter on an arrow's pick, R-P2EH0; Tab's pick and a recalled prompt's own row have
their name in the editor, so the target is shown, R-G9KB0), subject only to the hidden-menu and withdrawal checks.
Sending reads a command's name back to the raw value only while the name Farhelm inserted for the chosen command is
intact and the agent still advertises it; typed or pasted lookalikes stay literal (R-TVR0D, R-P8XKC). A choice is
matched by its escaped ID as well as its raw one. A choice the typed filter names exactly is highlighted ahead of the
active one, by the precedence Enter with the menu closed also uses, so the choice Tab completed is the one sent. The
highlight is held by the row's identity, never its index: the agent changing its rows never moves it to another; a
completed choice stays the pick until the next edit, arrow or click on another row. A completed agent command keeps its
identity across Tab and Enter until its name is edited or another row is completed, chosen with the arrows or clicked,
also after the menu closes (Tab closes it over every agent command not named as a built-in, and Escape closes the rest;
a name that reads as one of Farhelm's choice queries, such as `model pro` beside a `pro` model, keeps it closed while
the name is intact and Enter sends the command by it, even after an edit, since it would list Farhelm's choices and
never the command's row, and Enter sends what a click on it sends; once the agent withdraws a command Tab completed,
Enter reads the draft as typed, and the menu lists those choices again): arguments typed after the name keep it, and
with only whitespace after the name Enter sends what a click on that command sends (save for the `model` and `effort`
case below). For a name the escaping changed, a paste that lands in the name, or whose text repeats the name's escaped
spelling anywhere in the draft, also ends the identity, even one that leaves the text as it was, since the editor
reports only its active selection and pasted text must go out as written (R-3K9DF); on Wayland, where the editor's own
paste waits for another program's clipboard, it ends once the paste is handed to the editor, even if the editor then
drops the text because the user moved on (R-5W6NH); a paste after the name that does not repeat it keeps it, as typing
does. A name the escaping leaves as it is reads back to itself, so a paste never ends its identity unless it edits the
name. It is kept with the draft when the view is made again (R-F8PMQ), and a menu that a later edit opens again over the
intact name (Backspace over the space Tab added) has that command's row picked, save for a name that reads as a choice
query, over which it stays closed as above. A space or value typed after an agent command named `model` or `effort` ends
the identity, since the draft is then one of Farhelm's own choice queries, whose menu owns it whether or not it is
drawn; a command whose own name is already such a query (`model x`) keeps it. Once the picked row is withdrawn nothing
is highlighted, and Enter reads the typed text as with the menu closed (an arrow's pick withdrawn before a shown frame
drew it highlighted aside, above). Two exceptions apply to both withdrawn and hidden picks. Enter refuses the agent's
`/clear` even if the draft is still a partial filter like `/cl`. It also refuses to run Farhelm's `/clear` in place of
any other pick (for example, `/clear` typed and the agent's `/clearer` picked, or the agent's `clear ` completed as
`/clear  ` and then withdrawn). Keep the draft and chips intact and ask the user to choose again. The refusal ends when
the pick is shown again (listed and drawn highlighted in a frame drawn after the refusal and presented on screen,
R-TS3VJ, not merely listed or drawn; Tab meanwhile completes nothing) or the user edits, chooses another row or
dismisses the menu, except that for a completed agent command it lasts until the agent advertises it again (and, while a
menu is drawn over it, until it is shown again as above), its name is edited or another row is chosen, and for a pick
automatic or outside-press closure lost it lasts until the user edits the draft.

A submitted prompt (sent, on its way or queued) that comes back, through a history walk, put back after a reattach or
retracted, keeps its intent as a prompt until its leading name is edited or, as after Tab, what is typed after it brings
up Farhelm's own choices, even when its text names a built-in. The arrows do not end it: they move the menu's highlight,
Enter on a drawn row runs that row, and once the menu is dismissed Enter sends the prompt, as it does once the menu is
hidden unless the arrows left the highlight on a pick the hidden-menu refusal above covers (the agent's `/clear`, or any
row but Farhelm's own while the draft reads as Farhelm's `/clear`). A menu an edit opens over its intact name, drawn or
not, highlights that name's row (none opens over a name that reads as a choice query, as after Tab), and Enter never
refuses it as a missing pick: Enter sends it to the agent again, with the raw name while the agent advertises that
command and as shown once it does not, never as Farhelm's `/clear` or another built-in. A draft kept in the prompt
history (cleared with Ctrl+C or saved on leaving a history walk, R-F8PMQ) was never submitted and comes back as the text
it was, so a `/clear` the user typed still runs Farhelm's `/clear`, unless Farhelm wrote its name (Tab, a history walk
or a put-back). A history walk and a prompt put back after a reattach or a retraction show the whole leading command
name, words after a space included, escaped once as Tab writes it, a literal `<U+` included, whether or not the agent
still advertises the command, so a name read from the editor's record of the send or from an advertised command (below),
if spelled in literal escape notation, never reads as the escaped name of one holding that character (the first-word
readings escape nothing); that name, kept intact, is read back to the raw value when sent while the agent advertises it,
as a name Tab inserted is, and what the user wrote after the name comes back as it was. The history keeps prompts that
went out, which are raw, apart from drafts cleared with Ctrl+C or saved on leaving a history walk, which hold the
editor's own text and are never escaped again where they are already in its spelling, since escaping is not idempotent;
such a draft is read back to the raw value when sent only when Farhelm wrote its name (Tab, a history walk or a
put-back). Two entries that look the same but differ in that (a prompt sent with the raw name and one typed as its
literal notation) are kept apart, each sent as it was. Where the name ends comes from the editor's record, kept with the
drafts for the UI session (R-F8PMQ), of the agent command name each of a session's 64 most recently sent prompt texts
last went out under, or that it last went out as typed, in which case it comes back exactly as it went; two sends of the
same text share one record, the newer deciding. Older history without that record falls back to the commands advertised
when it comes back: the longest one the prompt starts with is its name, so long as nothing hidden follows it in what a
name could fill (to the first tab or control line break, at most 256 bytes, through U+2028 and U+2029, which a name may
hold). Otherwise, with nothing hidden there, the prompt is read by its first word, as it was, and a record of that word
keeps it a prompt when its arguments are edited away. With something hidden there, no command is assumed: that whole
stretch goes in escaped, the user's own characters there included, and is sent as shown unless the agent advertises a
command spelled exactly so; once an edit or a paste inside the stretch ends that, the first-word reading of the text as
shown takes over, so it stays a prompt while its first word is intact, and that word is sent as shown, never read back
raw. Such a kept draft without a record of its own is the user's text: its first word is shown escaped only when it
holds an invisible or direction-changing character, its arguments left as they were. Closing the menu with Escape
records a dismissal that holds until the next edit; that press only closes the menu, and a further one is the editor's
(R-DBDAA) once the half second of R-REG31 is over.

A built-in (`/clear`, `/model <choice>`, `/effort <choice>`) runs only while the surface is live and connected (not
ended, failed, lost or inert) and the agent is ready, and is never queued as a prompt is: while it is not, the draft
stays and a note says why. Farhelm's `/clear` also runs, by key or click, only once a frame showing the current
connection's conversation has been on screen (R-G9KB0, R-TS3VJ), uncovered by the reconnect card or the inert veil.
Until then the draft and chips stay, and a key press gets a note saying why. R-5NHH8's allowance for early input doesn't
apply, because `/clear` ends the conversation on screen (R-YT23K). Each built-in acts on the agent's protocol session,
which a starting agent does not have yet, so while it starts the note asks the user to try again once it is ready.
`/clear` is refused with the draft kept while the app sees a turn, a message on its way, waiting prompts, a permission
request, a form or a pending change (R-QHC43), and the supervisor refuses what the app cannot see. A message that Escape
already asked to stop doesn't count: its answer can have been lost (R-A70GF), and nothing would then get past it. The
note goes with the agent or the run it was about. A `/clear` the host refuses after the editor was emptied goes back
into the editor as the command it was, also beside attachments, which `/clear` never takes. With text in the editor or a
history walk under way it goes under Up instead. `/model` and `/effort` are not held back by a running turn. The
uncertain-send note stays visible across stream refreshes separately from upload notices. An agent's own command and any
other `/` text are prompts, sent as any prompt is. `/clear` keeps the attachment chips for the next prompt and follows
the newest rows, so the cleared conversation opens at its bottom; a snapshot alone never sets following (R-Q76YA).

The menu and an open form (R-YC4WY) are never up together: an open menu counts as the user being busy, so a form
arriving then waits on the activity line, and a `/` typed under a form that opened by itself puts the form away and
opens the menu as usual. With a form waiting, `/clear` is refused, and `/model` and `/effort` list their choices, whose
pick the host refuses.

enforced_by: test:tests.rs::a_clear_with_something_in_the_way_keeps_the_draft,
test:tests.rs::a_clear_steps_over_a_prompt_already_asked_to_stop, test:tests.rs::a_clear_the_host_refuses_comes_back,
test:tests/questions.rs::whatever_fills_the_editor_puts_the_form_away,
test:tests/questions.rs::a_waiting_form_holds_back_a_prompt_and_a_clear,
test:tests.rs::a_press_that_switches_away_keeps_the_menus_pick,
test:tests.rs::typing_a_slash_lists_the_built_in_commands_first_and_filters_as_you_type,
test:tests.rs::the_arrows_move_the_menus_highlight_and_enter_or_a_click_runs_it,
test:tests.rs::pointer_hover_never_moves_the_slash_menus_highlight,
test:tests.rs::tab_completes_the_open_menus_row_and_shift_tab_still_reaches_the_transcript,
test:tests.rs::a_click_on_a_slash_row_brings_focus_back_to_the_editor,
test:tests.rs::a_refused_click_after_a_withdrawn_pick_retires_the_note_and_never_highlights_clear,
test:tests.rs::escape_closes_the_menu_and_keeps_the_draft_and_the_turn,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_leaves_the_slash_menu_open,
test:tests.rs::the_menu_opens_above_the_editor_and_any_waiting_request,
test:tests.rs::a_restored_draft_and_a_history_walk_do_not_open_the_menu,
test:tests.rs::clear_asks_for_a_new_conversation_and_keeps_the_attachments,
test:tests.rs::a_clear_the_host_refuses_comes_back,
test:tests.rs::an_agent_clear_described_as_farhelms_is_told_apart_by_its_origin,
test:tests.rs::a_typed_clear_runs_farhelms_clear_whatever_the_agent_advertises,
test:tests.rs::a_long_description_never_cuts_the_origin_pill, test:tests.rs::every_command_row_is_named_with_its_origin,
test:tests.rs::the_origin_marks_keep_their_inks_and_turn_inverse_when_highlighted,
test:tests.rs::the_highlight_scrolled_to_under_the_headers_is_the_row_in_view,
test:tests.rs::an_uncertain_send_stays_visible_beside_an_upload_failure,
test:tests.rs::a_clear_with_something_in_the_way_keeps_the_draft,
test:tests.rs::a_refused_clear_keeps_the_draft_and_the_upload_warning,
test:tests.rs::a_hidden_agent_clear_never_runs_the_builtin, test:tests.rs::hidden_clear_history_returns_to_the_draft,
test:tests.rs::a_withdrawn_agent_clear_never_runs_the_builtin,
test:tests.rs::a_missing_agent_clear_never_submits_the_partial_draft,
test:tests.rs::a_withdrawn_agent_command_never_falls_back_to_clear,
test:tests.rs::a_pick_lost_with_the_link_never_falls_back_to_clear,
test:tests.rs::a_fragment_over_a_pick_lost_with_the_link_is_never_sent,
test:tests.rs::escape_over_a_pick_is_still_a_dismissal,
test:tests.rs::a_completed_agent_clear_lost_with_the_link_still_goes_to_the_agent,
test:tests.rs::a_view_made_again_keeps_the_menus_pick,
test:tests.rs::escape_then_a_view_made_again_is_still_a_dismissal,
test:tests.rs::ctrl_c_leaves_no_pick_over_the_draft_it_empties,
test:tests.rs::a_history_walk_brings_a_lost_pick_back_with_the_draft,
test:tests.rs::a_recalled_prompt_reading_like_the_draft_never_meets_its_lost_pick,
test:tests.rs::down_moves_over_the_rows_shown_not_a_list_shortened_since,
test:tests.rs::down_moves_over_the_shorter_list_once_it_is_shown,
test:tests.rs::after_refusing_an_arrow_onto_a_withdrawn_row_another_arrow_chooses_again,
test:tests.rs::down_skips_a_row_added_since_the_shown_frame,
test:tests.rs::a_stepped_onto_row_shown_again_is_an_ordinary_pick,
test:tests.rs::down_with_no_pick_starts_from_the_highlight_shown,
test:tests.rs::down_ignores_a_frame_replaced_before_it_went_up,
test:tests.rs::a_pick_withdrawn_before_it_was_shown_is_refused,
test:tests.rs::a_pick_seen_then_withdrawn_reads_the_draft_after_the_shorter_list_shows,
test:tests.rs::up_wraps_over_the_rows_shown_not_a_list_shortened_since,
test:tests.rs::an_unseen_live_pick_in_a_hidden_menu_is_no_withdrawn_pick,
test:tests.rs::a_recalled_prompts_own_row_withdrawn_unseen_still_sends_the_prompt,
test:tests.rs::an_unseen_pick_lost_with_the_view_is_an_ordinary_lost_pick,
test:tests.rs::a_refused_pick_the_agent_lists_again_waits_until_it_is_shown,
test:tests.rs::a_frame_drawn_before_a_hidden_refusal_never_shows_the_pick_back,
test:tests.rs::a_menu_over_a_refused_completed_command_waits_for_a_frame_showing_it,
test:tests.rs::a_refused_agent_clear_listed_again_waits_for_a_frame_showing_it,
test:tests.rs::a_relisted_picks_note_ends_once_a_frame_shows_it_with_no_key,
test:tests.rs::tab_then_enter_on_a_relisted_pick_waits_for_a_frame_showing_it,
test:tests.rs::a_relisted_pick_shown_only_before_its_refusal_waits_for_a_frame_after_it,
test:tests.rs::escape_ends_the_refusal_of_an_unseen_withdrawn_pick,
test:tests.rs::a_default_the_wheel_scrolled_out_of_view_is_not_run,
test:tests.rs::tab_then_enter_on_a_default_scrolled_out_of_view_waits_until_it_is_shown,
test:tests.rs::a_default_scrolled_back_but_not_yet_shown_is_not_run,
test:tests.rs::an_arrow_pick_scrolled_out_of_view_still_runs,
test:tests.rs::tab_completes_an_arrow_pick_scrolled_out_of_view,
test:tests.rs::a_wheel_turn_past_the_top_does_not_leave_enter_refusing,
test:tests.rs::a_scroll_away_and_back_in_one_gesture_is_not_run_unseen,
test:tests.rs::an_edit_scrolls_the_new_default_into_view,
test:tests.rs::a_menu_opened_fresh_scrolls_its_default_into_view,
test:tests.rs::a_default_partly_scrolled_out_of_view_is_not_run,
test:tests.rs::a_default_moved_since_it_was_shown_is_not_run,
test:tests.rs::a_default_the_agent_swapped_before_redraw_asks_to_choose_again,
test:tests.rs::a_restored_default_shown_only_before_its_refusal_waits_for_a_frame_after_it,
test:tests.rs::a_default_refused_over_an_empty_menu_ends_its_note_once_the_empty_menu_is_shown_again,
test:tests.rs::a_refused_default_withdrawn_at_once_never_sends_the_fragment_before_a_shown_frame,
test:tests.rs::tab_on_a_default_the_agent_swapped_before_redraw_asks_to_choose_again,
test:tests.rs::an_edit_ends_the_note_for_a_swapped_default, test:tests.rs::an_arrow_ends_the_note_for_a_swapped_default,
test:tests.rs::the_agent_restoring_the_seen_default_ends_its_note,
test:tests.rs::undo_between_press_and_release_cancels_the_click,
test:tests.rs::escape_between_press_and_release_cancels_the_click,
test:tests.rs::an_ordinary_press_and_release_on_a_row_runs_it,
test:tests.rs::a_row_that_replaced_the_pressed_one_is_not_run,
test:tests.rs::a_click_on_a_row_moved_in_an_unshown_frame_runs_nothing,
test:tests.rs::a_click_on_a_row_scrolled_in_an_unshown_frame_runs_nothing,
test:tests.rs::a_click_on_a_menu_raised_in_an_unshown_frame_runs_nothing,
test:tests.rs::a_click_on_a_menu_a_turn_just_moved_runs_nothing,
test:tests.rs::a_click_on_rows_moved_and_moved_back_in_unshown_frames_runs_nothing,
test:tests.rs::a_click_on_a_menu_back_from_hidden_in_an_unshown_frame_runs_nothing,
test:tests.rs::a_click_over_a_reconnect_in_an_unshown_frame_runs_nothing,
test:tests.rs::a_click_begun_after_only_a_covered_frame_runs_nothing,
test:tests.rs::enter_on_clear_over_a_reconnect_in_an_unshown_frame_runs_nothing,
test:tests.rs::enter_on_clear_after_only_a_covered_frame_runs_nothing,
test:tests.rs::a_frame_covered_before_it_went_up_does_not_let_clear_run,
test:tests.rs::a_click_after_a_reconnect_replaced_an_unshown_frame_runs_nothing,
test:tests.rs::a_click_on_a_row_drawn_before_a_reattach_runs_nothing,
test:tests.rs::a_click_on_a_row_drawn_before_the_new_snapshot_runs_nothing,
test:tests.rs::a_press_held_through_a_reattach_runs_nothing,
test:tests.rs::a_press_held_as_the_surface_goes_away_runs_nothing,
test:tests.rs::a_click_on_a_row_drawn_before_a_fault_restart_runs_nothing,
test:tests.rs::an_edit_and_a_redraw_between_press_and_release_cancel_the_click,
test:tests.rs::an_edit_undone_before_the_release_still_cancels_the_click,
test:tests.rs::a_lost_completed_command_advertised_again_retires_the_refusal,
test:tests.rs::a_built_in_command_waits_for_a_ready_agent_with_a_note,
test:tests.rs::a_value_command_waits_for_a_ready_agent_rather_than_being_refused,
test:tests.rs::an_ordinary_reattach_keeps_a_scrolled_up_reader_where_they_were,
test:tests.rs::typing_after_a_completion_goes_on_after_it,
test:tests.rs::a_choice_typed_exactly_is_highlighted_over_a_longer_active_one,
test:tests.rs::ctrl_c_closes_the_menu_with_the_draft_it_clears,
test:tests.rs::a_short_window_shrinks_the_menu_rather_than_covering_the_request,
test:tests.rs::tab_completes_the_agents_names_escaped_and_sending_reads_them_back,
test:tests.rs::a_withdrawn_row_never_moves_the_users_pick_onto_another,
test:tests.rs::a_menu_left_empty_by_the_agent_reads_the_draft_as_typed,
test:tests.rs::the_choice_tab_completes_is_the_one_enter_sends,
test:tests.rs::a_recalled_or_put_back_command_prompt_shows_the_agents_name_escaped,
test:tests.rs::a_recalled_multiword_command_shows_its_whole_name_escaped,
test:tests.rs::a_put_back_multiword_command_shows_its_whole_name_escaped,
test:tests.rs::a_recalled_prompt_with_an_unproven_name_shows_every_hidden_character,
test:tests.rs::put_back_escapes_the_whole_command_name_and_leaves_what_follows,
test:tests.rs::a_recalled_prompt_keeps_the_users_joined_emoji_after_the_command,
test:tests.rs::a_put_back_prompt_keeps_the_users_joined_emoji_after_the_command,
test:tests.rs::a_cleared_draft_keeps_the_users_joined_emoji,
test:tests.rs::old_history_without_a_record_shows_a_joined_emoji_escaped,
test:tests.rs::a_cut_back_old_recalled_prompt_with_a_hidden_argument_stays_a_prompt,
test:tests.rs::a_paste_into_an_old_recalled_prompts_hidden_argument_keeps_it_a_prompt,
test:tests.rs::an_unplaced_stretch_falls_back_to_its_first_word_as_shown,
test:crates/gui/farhelm-gui/src/drafts.rs::sent_prompt_records_are_bounded_and_the_newest_send_decides,
test:tests.rs::look_alike_command_names_recall_and_clear_as_themselves,
test:tests.rs::look_alike_command_names_come_back_after_a_reattach_as_themselves,
test:tests.rs::put_back_escapes_a_literal_look_alike_name_once,
test:tests.rs::put_back_escapes_a_look_alike_name_that_starts_with_a_space,
test:tests.rs::a_choice_completed_by_tab_stays_the_pick_when_the_agent_withdraws_it,
test:tests.rs::an_agent_command_named_as_a_built_in_is_listed_and_sent_to_the_agent,
test:tests.rs::tab_then_enter_on_an_agent_command_does_what_a_click_on_it_does,
test:tests.rs::a_withdrawn_completed_agent_command_never_falls_back_to_clear,
test:tests.rs::a_view_made_again_keeps_what_tab_completed,
test:tests.rs::a_value_typed_after_an_agent_model_command_belongs_to_farhelms_choices,
test:tests.rs::a_menu_reopened_over_a_completed_agent_command_keeps_it_picked,
test:tests.rs::a_hidden_menu_reopened_over_a_completed_agent_clear_refuses_until_dismissed,
test:tests.rs::a_pasted_argument_never_ends_the_pick_of_a_plainly_named_agent_command,
test:tests.rs::an_empty_paste_over_a_plain_agent_command_keeps_the_pick,
test:tests.rs::an_agent_command_named_like_a_choice_keeps_what_tab_completed,
test:tests.rs::tab_then_enter_on_an_agent_command_named_like_a_choice_sends_what_a_click_sends,
test:tests.rs::a_withdrawn_agent_command_named_like_a_choice_lets_the_menu_show_the_choice,
test:tests.rs::a_view_made_again_forgets_a_completion_the_user_replaced,
test:tests.rs::typed_or_pasted_text_naming_an_agent_command_goes_out_as_written,
test:tests.rs::a_recalled_literal_prompt_never_takes_a_lookalikes_raw_name,
test:tests.rs::a_paste_over_a_completed_agent_command_goes_out_as_written,
test:tests.rs::a_paste_ends_a_written_names_record_only_inside_the_name_or_spelling_it,
test:tests.rs::a_paste_from_another_program_over_a_written_name_ends_its_record,
test:tests.rs::a_recalled_agent_clear_stays_a_prompt,
test:tests.rs::a_recalled_agent_clear_the_agent_withdrew_still_goes_as_a_prompt,
test:tests.rs::a_typed_clear_cleared_and_recalled_still_runs_farhelms_clear,
test:tests.rs::an_agent_clear_put_back_after_a_reattach_stays_a_prompt,
test:tests.rs::a_prompt_that_went_out_comes_back_with_a_record_a_cleared_draft_without,
test:tests.rs::typing_over_a_recalled_agent_clear_hands_it_to_farhelms_clear,
test:tests.rs::a_menu_reopened_over_a_recalled_withdrawn_command_still_sends_the_prompt,
test:tests.rs::a_hidden_menu_reopened_over_a_recalled_agent_clear_still_sends_the_prompt,
test:tests.rs::a_hidden_menu_refuses_an_arrow_pick_of_another_row_over_a_recalled_prompt,
test:tests.rs::the_arrows_never_end_a_recalled_prompt,
test:tests.rs::enter_on_a_row_arrowed_to_over_a_recalled_prompt_runs_that_row,
test:tests.rs::a_put_back_agent_clear_stays_a_prompt_in_a_view_made_again,
test:tests.rs::the_not_ready_note_shows_beside_a_dropped_prompt_after_a_restart,
test:tests.rs::a_set_aside_completed_agent_command_keeps_its_record_in_the_history,
test:tests.rs::a_set_aside_typed_clear_still_runs_farhelms_clear

### R-K1HWE: Where the answer keys are read

Beyond R-N40W8 and the GUI's R-AMSNJ: `y`, `a`, `n`, the digits 1 to 9 and Alt with one of them are read by the
surface's root `capture_key_down` (an option past the ninth has no key, so neither its button nor the bar's line of keys
shows one), which stops a key it takes so it never types; Kit's field binds none of them. Up, Down and Enter are Kit's
bindings, so they reach the surface through the editor's `on_vertical_if` hook and its `Submitted` event instead. Every
one checks the guard against `cx.background_executor().now()`, the clock the tests advance, from uncovered presentation
of the current request in an active window (`ticker::is_active`, never the platform's flag, R-ARD2Y, R-SF45Q), and
checks composition. Keys and clicks act only on that same connection, request, action details and ordered choices, while
the surface is live, not inert and not behind a focus-taking layer (`layers::focus_layer_open`, so the slash menu, which
never takes focus, does not count), no agent approval card is waiting (`PendingApproval` in `session::current_store`; a
standalone `Notice::LateAnswer` does not count) and the window is active. Rebuild the option mapping and restart the 400
ms guard on any change to them. Losing any of those conditions, or hiding the surface (`tab_hidden`, parking included),
disarms the guard, each option's presentation and a click begun before it, and keeps the highlighted answer. The next
uncovered frame shown in an active window starts the guard over and presents each option again. Approval cards reach the
view through the store, so `follow_store` disarms the bar and any open form when the first card arrives and when the
last one clears, even with no draw in between, and asks for a redraw when a request or form waits. The bar's answer
buttons are drawn busy and the line of keys is hidden, its room kept, whenever `ask_ready` refuses. What refuses only
one option or one key changes neither: a clipped option, an option ID that another option shares, a composing input
method. The look follows at the next draw, so every handler still checks for itself. A card can wait for long with the
bar in plain sight and the editor focused, so meanwhile the line says why, as do the buttons' help and names. The keys
then go to the editor. A ticker deadline (R-2HHWP) that starts with the guard and is cancelled with it asks for the draw
that ends the pause; it decides nothing about an answer. Identical uncovered redraws in an active window keep the guard,
unless the draft is gone since the last one: that restarts it and drops a click begun before it, but keeps what the user
has already seen of the options. Comparing draws sees every way the editor empties, because GPUI draws a changed window
before it handles the next key. A click doesn't draw first, so the check every answer passes also refuses while the
draft is gone but no draw has seen it. Refuse ambiguous or stale answers. A new connection that shows the identical
request restarts the guard but keeps the highlighted answer. A change to the request puts the highlight back on its
first answer. The time the supervisor observed the request is display metadata (R-6A50T). Omitting it to fit a snapshot
changes neither the answer target nor the options and must never move the highlight from Reject to Allow.

Key each button and its label by request presentation and option identity (R-SAMRN). Keep ambiguous duplicates distinct
and unanswerable. Help prefers below on hover and keyboard focus (R-RKT1Z).

Require the target button wholly visible, both in the options viewport and inside the window's visible area, and
presented in an uncovered, active view for all shortcuts above, editor Enter, a focused button's Enter or Space, and
clicks. Check again after scrolling, resize or reconnect, and after the bar was covered, its window inactive or its
surface hidden. A click on a clipped option cannot answer, even if the option scrolls into view before release. Consume
an otherwise valid answer key for a partly or wholly hidden option and scroll to it without answering. Where a narrow
window cuts it off (R-3WZ1J), scroll the main row sideways too. Show it in full if it fits. A taller option can be read
by scrolling but cannot be chosen until it fits. Require a fresh press after presentation. Scrolling alone changes
neither the highlight nor the guard. The editor's `on_vertical_if` scrolls to the new highlight on Up or Down. This
exception to R-P2EH0 leaves slash-menu choices alone (R-51AQN).

Escape's stop is not an answer key and waits for no guard, but needs a fresh press and the request shown on this
connection. With no turn open it refuses no request while an agent approval card waits (R-WSGMQ). A stop of an open turn
still goes out then, and cancels what that turn has asked (R-HCKBW).

Only a fresh press answers or moves the highlighted answer. The listener reads the key-down's `is_held` and lets an
auto-repeat, Alt with a digit included, go on to the editor unanswered, where it types as any held key does. The
`Submitted` event carries the same flag for Enter, and a held Enter does nothing (R-9K1CK). Up and Down arrive as Kit's
actions, which run before any key listener (R-RP3S2), so the arrow hook reads the flag from the focus coordinator's
record of the key-down, made before any binding runs (R-7H6BW). A held arrow that would move the highlighted answer is
taken and leaves it where it is, also while the request takes no answers; one that walks the open slash menu or the
history, or moves the caret, repeats as usual. The guard and the empty editor cannot stand in for the held flag: a click
on a slash-menu choice empties the editor and leaves focus there, so a key held since before the click would otherwise
answer, or walk the highlighted answer to another option, as soon as the guard is over.

The held flag covers what the platform marks. On Wayland GPUI's own timer repeats a key the keyboard sent and marks each
repeat, and on macOS the flag is the event's own repeat mark. A single ASCII character an input method commits on
Wayland arrives instead as an unmodified key-down that is never marked held, so it cannot be told from a new press by
the flag. Such commits and GPUI's replays of held-back chord keys are the only key-downs in a real session that carry no
native key identity (`vendor/README.md`, "The patch layers", native-key), so a plain key without that identity never
answers and types instead. Alt with a digit, Enter and clicks are unaffected, and a macOS input method's text goes
straight to the editor without reaching the listener. X11 never sets the flag. It is not built (R-XQ4XS), and building
it means revisiting this rule.

A form (R-YC4WY) reads its keys in the same `capture_key_down`, the editor's hooks and, once it has focus, its scrolling
body (`view/question_dock.rs`). A form and a permission request are never drawn together, so their keys can't be
mistaken for each other. Submit, Decline and Cancel question check the same clock, from the first uncovered frame shown
in an active window, and need the same connection and the very form that waits. The guard starts over after everything
that restarts a permission's but the editor emptying, after a reconnect that shows the form again, and when the form
changes between its steps and its review, where the button in that place means something else. A press counts only if
the button was usable when it began and its `click_count` is at most 1; both permission option buttons (`ask_bar`) and
form Submit, Decline and Cancel buttons (`act_button_with`) also set `Button::first_click_only(true)` so later clicks of
a double-click neither answer nor move focus on Linux. Arrows, options, steps, Minimize and Stop turn wait for nothing
and keep accepting rapid clicks: none of them answers.

The bar and form share `AnswerGuard`. Measure from presentation before setting the `ticker::after` redraw deadline, or
the redraw can come too early. On cover, `follow_dock` disarms even a frame waiting for presentation so it can't start
the guard or scroll to a stale tab. While `dock_ready` refuses, `act_button_with` draws the actions busy (R-7Q1B1) and
the hidden key hint still sizes `DOCK_KEYS_ID`. Only while an approval card waits on a live form that isn't sending,
overlay `DOCK_BLOCKED_ID` there as status text and give the same reason in the buttons' tooltips and after each label in
`Button::accessible_name`. Leave the slot blank for every other refusal, including sending or disconnect with an
approval card waiting.

A form that opened by itself leaves focus in the editor, which stays laid out at no height so the platform's input
method keeps its target. It is taken up by an arrow, Tab, a click in it, or focus arriving in it, and by Enter, Space or
a digit only after the guard. Judge that at the key, not at the last frame, since a second letter can come before the
frame that shows the first. A held key, a digit without a native key identity and marked text are typing. Whatever ends
up in the editor puts the form away at the next frame, so nothing typed is ever out of sight.

enforced_by: test:tests/questions.rs::what_ends_the_wait_needs_a_whole_click_after_the_guard,
test:tests/questions.rs::form_actions_brighten_without_input,
test:tests/questions.rs::a_cover_cancels_a_form_still_waiting_for_presentation,
test:tests/questions.rs::a_waiting_approval_explains_blocked_form_actions,
test:tests/questions.rs::an_approval_does_not_mask_sending_or_disconnect,
test:tests/questions.rs::a_live_form_can_change_steps_and_type_under_an_approval,
test:tests/questions.rs::a_double_click_never_submits_declines_or_cancels_a_form_but_steps_stay_fast,
test:tests.rs::a_double_click_never_answers_a_permission_request,
test:tests/questions.rs::a_cover_restarts_the_forms_guard,
test:tests/questions.rs::a_new_guard_leaves_focus_on_the_button_it_was_on,
test:tests/questions.rs::turning_one_form_down_leaves_the_next_alone,
test:tests/questions.rs::the_buttons_dont_move_when_the_text_box_loses_focus,
test:tests/questions.rs::a_prompt_begun_as_a_form_arrives_stays_that_prompt,
test:tests/questions.rs::whatever_fills_the_editor_puts_the_form_away,
test:tests/questions.rs::only_fresh_presses_of_real_keys_pick_and_send,
test:tests/questions.rs::an_input_method_in_the_form_keeps_its_keys,
test:tests/questions.rs::a_permission_request_takes_the_place_of_an_open_form,
test:tests.rs::ask_keys_wait_out_the_guard_and_a_draft_takes_only_alt_digits,
test:tests.rs::ask_shortcuts_reveal_hidden_answers_and_wait_for_presentation,
test:tests.rs::ask_last_answer_at_fractional_scale_uses_the_drawn_edge,
test:tests.rs::a_partly_clipped_ask_button_refuses_clicks_and_shortcuts,
test:tests.rs::a_key_scrolls_to_an_answer_outside_the_window_before_giving_it,
test:tests.rs::a_click_on_the_visible_strip_of_an_answer_gives_nothing,
test:tests.rs::an_answer_inside_a_wide_window_needs_no_scrolling,
test:tests.rs::ask_arrows_reveal_the_pick_and_enter_checks_it_after_reconnect_and_resize,
test:tests.rs::focused_ask_buttons_reveal_before_answering_and_stay_scrollable_while_busy,
test:tests.rs::ask_button_help_prefers_below_on_hover_and_focus,
test:tests.rs::an_empty_editors_single_keys_and_arrows_answer_with_the_drawn_option,
test:tests.rs::answer_keys_wait_while_an_input_method_composes,
test:tests.rs::a_held_key_never_answers_across_a_click_and_a_fresh_press_does,
test:tests.rs::an_input_method_commit_types_rather_than_answering,
test:tests.rs::a_reconnect_that_reorders_a_requests_answers_restarts_the_guard_and_keys_follow,
test:tests.rs::a_changed_request_restarts_the_guard_and_an_unchanged_redraw_does_not,
test:tests.rs::ambiguous_requests_and_answers_send_nothing,
test:tests.rs::the_guard_starts_when_the_request_is_shown_not_drawn,
test:tests.rs::the_guard_starts_over_when_the_reconnect_card_goes,
test:tests.rs::the_guard_starts_over_when_an_inert_surface_comes_back,
test:tests.rs::the_guard_starts_over_when_a_dialog_closes,
test:tests.rs::the_guard_starts_over_when_the_window_is_active_again,
test:tests.rs::the_guard_starts_over_when_no_frame_was_drawn_while_inactive,
test:tests.rs::the_guard_starts_over_when_a_hidden_surface_returns,
test:tests.rs::the_guard_starts_over_when_an_approval_card_goes,
test:tests.rs::an_approval_card_that_comes_and_goes_without_a_redraw_still_restarts_the_guard,
test:tests.rs::an_approval_card_cancels_a_press_on_an_answer,
test:tests.rs::a_click_or_key_on_the_frame_before_an_approval_card_draws_answers_nothing,
test:tests.rs::an_approval_card_resets_per_option_visibility,
test:tests.rs::the_ask_bar_offers_no_answers_while_an_approval_card_waits,
test:tests.rs::a_held_back_answers_name_keeps_its_label_escaped,
test:tests.rs::a_new_request_looks_answerable_only_once_its_guard_is_over,
test:tests.rs::a_guard_cut_short_does_not_end_the_next_ones_dimmed_look,
test:tests.rs::an_emptied_editor_pauses_the_answers,
test:tests.rs::the_pause_after_a_message_holds_clicks_and_alt_digits_and_lets_typing_through,
test:tests.rs::a_click_held_through_the_pause_after_a_message_answers_nothing,
test:tests.rs::a_held_arrow_recalls_nothing_while_the_answers_pause,
test:tests.rs::nothing_moves_when_the_ask_bars_look_changes,
test:tests.rs::a_late_answer_notice_alone_leaves_the_guard_alone,
test:tests.rs::a_click_on_the_frame_before_a_cover_answers_nothing,
test:tests.rs::a_window_pinned_active_answers_though_the_platform_calls_it_inactive,
test:tests.rs::the_slash_menu_leaves_the_guard_alone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surfaces_waiting_request_gets_a_new_guard_on_return,
test:tests.rs::a_request_resolved_and_asked_again_in_one_delivery_is_a_new_request,
test:transcript.rs::a_second_request_under_a_waiting_id_never_takes_its_record,
test:transcript.rs::a_waiting_requests_record_outlasts_a_replayed_request_under_its_id,
test:transcript.rs::a_resolution_cut_from_its_request_never_names_a_waiting_request,
test:tests.rs::ask_options_past_the_ninth_show_no_key_hint

### R-1S9PD: Attachments become chips

Beyond R-PGWZB, each surface has its own uploads. An ordinary paste in the editor offers files and images before the
editor takes text. A drop and Paste via file upload use the same admission rule, including text offered as a file. An
agent still starting can take files. Once the agent ends, fails to start or loses its session, refuse new offers before
upload with the closed line's words. Keep the line itself. The draft's chips stay drawn beside it, removable: those the
draft held when the surface closed, and those of uploads admitted before it closed that finish after, which would
otherwise sit on the host and on the kept draft with nothing on screen (R-EDBS2). A dictated recording that finishes
then makes no chip. It stays at its session for a new Send (R-27FD6). Removing a chip there drops it from the kept draft
as it does with the editor drawn (R-F8PMQ). While the surface is inert no chip is drawn (R-WHJ9X, R-CZFGC, R-40VYY); the
draft keeps them for when it is not.

The 32 slots are the prompt's path bound (R-MQ6EB). Count each admitted item once, from admission through any wait,
directory check and transfer until its chip takes the slot or it fails visibly. No other offer can take that slot in the
handoff. When the offer exceeds the available slots, refuse it before queueing any item and say that none of that offer
was uploaded. A later free slot never retries the offer. Earlier offers keep their slots. A failure or chip removal
frees a slot for a later offer.

Show the refused count and the limit at once. An upload finishing, scrolling the transcript or showing the note about a
prompt that did not go (R-A70GF) must never hide the refusal. A later attachment offer or successful prompt submission
can replace it. Show a closed surface's refusal alongside that prompt note too.

Submission never waits for uploads. Each completed upload gives the draft a removable chip. Submission takes the
remaining chips' raw host paths as attachments and clears the chips, leaving outstanding uploads for the next draft.
Removing a chip drops its path from the prompt and leaves the uploaded file alone. Refuse a kept draft with more than 32
chips by count, leaving it intact. A handed-back prompt's attachments (taken back, refused or cut off) come back as
chips only into an editor with no text, chips or uploads under way and no history walk under way (the editor then shows
an entry, not the draft the walk set aside, R-F8PMQ); otherwise none come back, its text goes to the prompt history, and
the note says how many files to attach again (R-DBDAA, R-A70GF). An attachment count refusal never says the prompt is
too long.

The terminal set alone routes carried upload notices once a remembered tab's restore settles (R-6YTCT, R-P79B4). Only
when no shell tab is chosen does it hand them to the direct-agent surface.

enforced_by: test:tests.rs::a_dropped_file_rides_the_next_prompt_as_a_removable_chip,
test:tests.rs::a_file_past_the_bound_is_refused_by_the_count,
test:tests.rs::a_file_dropped_on_a_closed_surface_is_refused,
test:tests.rs::a_drop_must_fit_beside_chips_and_outstanding_uploads,
test:tests.rs::a_starting_agent_can_reuse_a_failed_uploads_slot,
test:tests.rs::a_queued_directory_holds_its_slot_until_it_fails,
test:tests.rs::paste_shares_the_attachment_limit_and_removing_a_chip_frees_a_slot,
test:tests.rs::submitting_leaves_outstanding_uploads_for_the_next_draft,
test:tests.rs::a_refused_drop_and_an_unsent_prompt_stay_visible_as_the_last_upload_finishes,
test:tests.rs::a_closed_surface_shows_both_the_dropped_prompt_and_the_file_refusal,
test:tests.rs::files_added_meanwhile_keep_a_retraction_out_of_the_editor,
test:tests.rs::a_prompt_handed_back_during_a_walk_never_joins_the_set_aside_draft,
test:tests.rs::a_late_upload_after_a_failed_setup_keeps_its_chip_with_the_draft,
test:tests.rs::a_file_finishing_after_a_failed_setup_shows_a_removable_chip_beside_the_failed_line,
test:tests.rs::a_closed_surfaces_chips_are_hidden_while_it_is_inert,
test:tests.rs::a_closed_surface_with_chips_still_refuses_a_new_file,
test:tests.rs::a_file_or_image_another_program_holds_pastes_as_a_chip,
test:tests.rs::an_image_beside_a_text_label_pastes_as_the_image,
test:tests.rs::a_cut_off_prompt_comes_back_with_its_chips_under_the_names_they_showed,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_direct_agent_sessions_restored_tab_takes_the_carried_upload_notice

### R-F8PMQ: The draft outlives the view, not the UI session

Every edit, every change the surface makes itself (`set_text` reports none) and every change to the slash-command menu's
pick (an arrow, a close that lost it) writes the draft, chips and recordings (R-04EA0) to `drafts::PromptDrafts` under
the current UI session, with the agent command name Farhelm wrote into it (Tab's completion, or a prompt put back or
retracted) while that name is intact (R-51AQN), and the slash-command menu's pick (the open menu's highlighted row, or a
pick it lost when the editor went, an outside press closed it, or a history walk closed the hidden menu) while the draft
is still the text it was picked over (R-51AQN); the editor is seeded from it when made. A reset makes a new UI session,
which finds nothing (R-PFA82). A history walk shows entries without touching the kept draft, and leaves out an entry
with no text or only blank text, such as a prompt that had only files, since it would look like an empty editor;
stepping back out of the walk (Down past the newest entry, or either arrow when the history emptied under the walk)
restores the set-aside draft, its recordings, its intact command record and its lost pick into the editor without adding
it to the prompt history. Leaving a walk any other way — sending a prompt, running a built-in, clearing a non-empty
shown entry with Ctrl+C, editing a shown entry, or pasting over a shown entry's escaped command name — appends a
non-empty set-aside draft to the session's prompt history, which `drafts::PromptDrafts` keeps for the UI session with
drafts cleared with Ctrl+C and prompts handed back. The draft keeps its intact completed command record and leaves out
attachment chips, recordings and a lost slash-menu pick. On Ctrl+C over a non-empty shown entry, the shown entry is
appended first and the set-aside draft after it, so Up recalls the set-aside draft before that entry. Prompts the host
holds or that are still on their way come first under Up because the history lists them after kept drafts.

What the user entered in a waiting form (R-YC4WY) is kept in the same place and for as long, with whether the form was
open and what became of the last answer to it. It holds the whole form it belongs to and comes back only for a form that
asks exactly the same, since a request ID can come back for another question (R-FW5K0). It goes as soon as the form is
settled, by anyone. The prompt draft is untouched by a form that takes the editor's place, a history walk included.

enforced_by: test:tests/questions.rs::a_reopened_session_keeps_the_answers_of_the_same_form_only,
test:tests/questions.rs::a_form_put_away_keeps_what_was_being_composed_and_stays_away,
test:tests/questions.rs::what_became_of_an_answer_outlives_the_view,
test:tests/questions.rs::a_form_goes_with_its_agent,
test:tests.rs::up_and_down_walk_the_prompt_history_back_to_the_draft,
test:tests.rs::a_cut_off_recording_survives_handback_and_remount,
test:tests.rs::voice_preserves_the_draft_set_aside_during_a_walk,
test:tests.rs::hidden_clear_history_saves_the_pick_across_a_remount,
test:tests.rs::a_remounted_view_opens_on_the_kept_draft, test:tests.rs::a_view_made_again_keeps_what_tab_completed,
test:tests.rs::a_view_made_again_forgets_a_completion_the_user_replaced,
test:tests.rs::a_view_made_again_keeps_the_menus_pick, test:tests.rs::a_press_that_switches_away_keeps_the_menus_pick,
test:tests.rs::escape_then_a_view_made_again_is_still_a_dismissal,
test:tests.rs::ctrl_c_leaves_no_pick_over_the_draft_it_empties,
test:tests.rs::a_paste_over_a_walked_entry_ends_the_walk_as_an_edit_does,
test:tests.rs::a_setting_filled_during_a_walk_leaves_the_kept_draft_alone,
test:tests.rs::an_edit_after_a_fill_during_a_walk_is_the_new_draft,
test:tests.rs::a_prompt_handed_back_during_a_walk_never_joins_the_set_aside_draft,
test:tests.rs::a_late_upload_after_a_failed_setup_keeps_the_draft_a_walk_set_aside,
test:tests.rs::a_file_finishing_after_a_failed_setup_shows_a_removable_chip_beside_the_failed_line,
test:tests.rs::down_after_a_restart_brings_back_the_draft_a_failed_run_left_mid_walk,
test:tests.rs::down_brings_back_the_draft_when_the_walked_held_prompt_goes,
test:tests.rs::up_brings_back_the_draft_when_the_walked_held_prompt_goes,
test:tests.rs::a_late_paste_is_dropped_once_the_user_moved_on_and_one_that_lands_is_kept,
test:tests.rs::sending_a_recalled_prompt_keeps_the_set_aside_draft_in_the_history,
test:tests.rs::local_prompt_history_survives_switching_sessions_until_a_reset,
test:tests.rs::a_cleared_draft_holding_a_completed_command_is_recalled_as_it_was,
test:tests.rs::running_a_recalled_built_in_keeps_the_set_aside_draft_in_the_history,
test:tests.rs::ctrl_c_over_a_recalled_entry_keeps_it_and_then_the_set_aside_draft,
test:tests.rs::ctrl_c_over_a_held_prompt_keeps_the_draft_behind_the_prompts_still_held,
test:tests.rs::an_edit_during_a_walk_keeps_the_set_aside_draft_in_the_history,
test:tests.rs::a_walk_from_an_empty_editor_adds_no_blank_entry,
test:tests.rs::a_set_aside_draft_keeps_no_lost_pick_in_the_history,
test:tests.rs::stepping_back_out_of_a_walk_adds_nothing_to_the_history,
test:tests.rs::a_refused_send_keeps_the_walk_and_its_draft,
test:tests.rs::a_refused_built_in_keeps_the_walk_and_its_draft,
test:tests.rs::up_passes_over_messages_that_had_only_files,
test:tests.rs::arrows_choose_the_answer_after_a_message_that_had_only_files

### R-2TX7X: A form's answers are judged apart from its drawing

`question.rs` holds a waiting form with everything entered in it, and says what may go out. It never sends. The view
asks the guard (R-K1HWE) first, then the model.

The request gives fields in an order and says nothing about how two of them relate, so neither does the model (R-K9N6P).
A choice shares its screen with a text field only when the form has just those two, in either order, the text is
optional and it has no format. Their names never matter. When both hold an answer, both go out, and the screen says so,
since the text could be taken for a replacement of the choice.

A field without an answer is left out of what is sent. That is different from an empty text, an empty selection, `false`
and zero, which are answers. So a yes-or-no field starts with neither chosen unless the request proposes one, and the
review shows `Skipped`. A user who empties a text field or toggles every option off gave no answer. The one exception is
a field whose own default is empty: that default stands until the user skips or clears the field. Declared defaults are
filled in, in plain sight, and go out only with the user's Submit.

`farhelm_proto`'s shared check judges every value, here for the user's sake and again at the supervisor (R-77XBE). The
model adds only whether what was typed is a number at all. What is wrong with a field shows once the user tries to go on
from it, except a text that has grown too long, which shows at once. The review opens only when every field is right,
and otherwise the form goes to the first one that isn't. A step opened from the review goes back to it.

`Form::is_for` compares the whole request but the time it was asked, since a request ID can come back for another
question and a reconnect can lose the time (R-FW5K0, R-6A50T).

enforced_by: test:question.rs::only_a_choice_with_an_optional_text_shares_a_screen,
test:question.rs::a_choice_and_the_text_beside_it_go_alone_or_together,
test:question.rs::no_answer_is_told_apart_from_an_empty_one,
test:question.rs::a_long_form_goes_step_by_step_to_a_review,
test:question.rs::the_review_waits_for_every_step_to_be_right,
test:question.rs::a_text_that_grew_too_long_says_so_at_once_and_the_rest_waits,
test:question.rs::answers_too_large_to_send_together_are_refused_before_they_go,
test:question.rs::the_highlight_starts_on_the_proposal_and_wraps, test:question.rs::a_form_is_recognized_by_all_it_asks,
review

### R-04EA0: Tracking an inserted instruction

The editor reports only that its text changed, and nothing for a change the surface makes itself (R-F8PMQ). Find every
change by comparing the text before and after (common start and end). Where that is ambiguous at the instruction's edge,
drop the range so the text shows in full. An edit that leaves the instruction's bytes in place counts as outside it.
Putting a prompt back can escape its command name, and sending can turn the name back to its raw form (R-51AQN). Move
the range by the same amount each time.

A recording belongs to its chip. Removing the chip drops the recording and leaves the text. A dropped range leaves the
recording with its length and path.

Chips stay in place while a history walk shows another entry (R-F8PMQ), so a prompt sent or edited from that entry
carries its recordings without a range. The range comes back only with the set-aside draft. An instruction inserted
during a walk gets its range in the set-aside draft.

enforced_by: test:tests.rs::recording_ranges_follow_edits_and_chip_removal,
test:tests.rs::a_recording_follows_text_accepted_by_unmarking,
test:tests.rs::an_upload_keeps_recording_ranges_current_during_composition,
test:tests.rs::recalled_text_never_borrows_the_drafts_recording_range,
test:tests.rs::retracted_recording_follows_the_escaped_command_name,
test:tests.rs::voice_preserves_the_draft_set_aside_during_a_walk, test:view.rs::ambiguous_edges_lose_the_instruction

### R-NZ6AQ: A copy is the drawn text

Beyond R-Z6HX9: selection is by whole rows, by index into the view's cached rows, and is dropped when a snapshot
rebuilds the rows, a fold opens or closes, the surface goes inert (R-NFHM0), or the rows it covers change (R-9AFFA). The
copy joins each selected row's sentence as `HostSentence::shown_text` gives it (the same builder the row draws with, so
markdown markers are gone and host values are escaped), plus its stat and visible timing. A folded row cut at the pane's
edge copies its whole sentence, without the edge's `…` but keeping the `…` in each shortened path (R-Z6HX9). A
work-group header copies its full untruncated summary with the time it displays, even when a narrow pane shortens the
counts, the label or the failures on screen, and never what the group holds. Use the row's timing metadata and the clock
reading from the draw so a copy between ticks matches the display. Omit the gutter, disclosure marks, body rule and
hover-only text. Write with `components::write_clipboard`, which counts the write (R-1JGRX).

Use R-Z6HX9's table spelling across all cells, including offscreen ones, with `shown_text` giving each explicit cell.
Selection keeps the usual metadata. Copy table writes the complete retained table including headings without metadata
through the same tracked writer. Neither reflow nor an append below the selection changes it.

On a Mac, the Edit menu's Copy and Cmd+C copy them from anywhere in the surface (R-C65ZF, R-KJ5VF). Either copies the
editor's own text selection instead while the editor is drawn, holds focus and has text selected. A selection Kit kept
in an editor that lost focus or is not drawn never takes precedence.

The row of a settled form (R-YC4WY) copies what it shows, folded or open, with its age. A waiting form isn't in the
transcript and can't be selected as rows. While its text field has focus, copying means that field's selection, as the
editor's.

enforced_by: test:tests/questions.rs::an_opened_row_shows_all_that_was_asked_and_sent,
test:tests.rs::a_drag_across_rows_copies_what_they_show,
test:tests/work.rs::a_narrow_heading_keeps_its_failures_and_copies_everything,
test:tests/work.rs::a_selection_in_open_work_outlasts_the_calls_that_reword_its_heading,
test:tests.rs::a_cut_drawer_copies_its_whole_line_and_offers_no_links,
test:tests.rs::a_clock_tick_preserves_the_selection_and_copy_uses_the_displayed_times,
test:tests.rs::a_selection_goes_when_the_rows_above_it_change,
test:tests.rs::the_edit_menus_copy_copies_selected_rows_from_the_transcripts_stop,
test:tests.rs::a_selection_left_in_a_hidden_editor_does_not_block_copying_the_rows,
test:tests.rs::a_selection_left_in_an_unfocused_editor_does_not_block_copying_the_rows,
test:tests/tables.rs::copy_table_copies_what_every_cell_shows,
test:tests/tables.rs::a_selection_copies_whole_table_rows, test:tests/reach.rs::leaving_out_rows_shows_in_nothing

### R-NFHM0: How a row's links are found and followed

Beyond R-Z6HX9, recognize complete addresses and paths in the row's displayed host text across style boundaries
(`farhelm_grid_model::text_links`). A fragment recognized only when a styled span is read in isolation is ambiguous and
gets no separate link. For example, `**https://one.example**:bad/docs` offers no link to `https://one.example`. Keep
only matches that neither contain nor touch an escape in the whole row (`HostText::plain_stretches`). A printed address
that `web_target`'s strict rule refuses is no link. While a folded row is cut at the pane's edge, none of its links gets
a hover, check or click. Judge that from the painted layout. The ask bar's copy of a request's own details offers none.
The file name in a recording's header, open or closed, offers no link (R-MQKCY). It could resolve to another file in the
session's directory. The full path inside is never shortened and links only as a whole, like an attachment row's.

Within tables recognize across styles only inside one cell, applying length limits to the original line. Never link an
altered target or fragment. Use clipped painted probes and require the whole target in view. Discard stale hits, checks
and presses on pan or reflow. Apply the toggle hold to links moved under the pointer by table layout or pan, keeping
ordinary vertical scroll hover refresh.

A shortened path and a label that differs from its target are controls that reveal the line. No link may contain or
touch either one. Never check or link a shortened path, even if its visible tail looks like a path on its own. A target
spelled out in an opened line is a link only if the recognizer accepts all of it, apart from a `:line` suffix on a
Markdown target. An attachment links only as one recognized path, with no suffix exception. Opening or closing a line,
any drawer or its `… N more lines`, or a group of either level, and a table's layout or pan, hold back whatever link
lands under the pointer until the pointer moves. It gets no hover or check, and a click there does nothing, without a
refusal. Neither a rebuild that draws the same link there nor a key press ends this hold. A different link that
scrolling or new output brings there later responds as usual. This keeps the second click of a double-click from
following a link the first click just moved into place. Otherwise, in an opened line, a click on a live link belongs to
the link, a click on a table's address or path that is cut off does nothing, and a click anywhere else closes the line.

The pointer is mapped to a link by the row's drawn text itself (`TextProbe`: the GPUI text layout of the last painted
frame), never by measuring the monospace face, so wrapping and emphasis cannot shift a link from where it is drawn. A
probe answers nothing until its row has been painted. Only a row or cell that holds a link gets a probe, and the links
are kept only for the rows with one, by row index (`TranscriptLinks`), so looking for the link under the pointer never
goes through a long transcript without links. A hover, a press and a refusal's hold are on the row by index and by
identity (`RowIdentity`), the link's number in the row and what it does; a redraw in which that row does not hold that
link at that number ends them. So does one that leaves the row out (R-9AFFA), which then has no probe and no link. A row
that comes into reach asks about no file by that alone. Only a pointer on its link does. The display, and an Escape that
puts it away, belong to that hovered copy, so another copy of the same address gets its own display. Scrolling,
following new output and rows rebuilt in place move text under a pointer that has not moved, so after every paint, while
the pointer rests over the transcript with no press or selection drag under way, the hover is looked up again where the
pointer is: a link that moved away loses its hover and its display, and one that moved under the pointer gains them
unless opening or closing a line, a drawer or a group, or a table's layout or pan, put it there (R-Q76YA's scrolling is
untouched). A change of the gap above a short transcript (R-Q76YA) moves its rows too: new output, a fold, a resize. It
drops a link press under way and keeps the release from opening or closing a line, a drawer or a group, since what the
user pressed is elsewhere now, and a hover ends if its link left the pointer. It doesn't arm the hold: a link that new
output brings under a resting pointer this way gets its usual hover. A fraction of a pixel, as a fractional display
scale can produce with nothing changed, is no move. The same link found again keeps its hover, its check and any hold,
except that all three go when the table under the pointer is panned, also by a wider pane that pulls its view back, or
its columns or indentation change, or when the rows move because a pinned heading comes, goes or changes its height.

A link click needs one primary press and its matching release on the same link. The press also starts a row selection.
Another press or a release of a different button anywhere in the window cancels both the pending click and the
unfinished selection. So does the set choosing a shell tab, or the session pane parking the set for another session
(R-CZFGC), which also withdraws the row probes and marks the transcript as not drawn until the next draw, so a press
dispatched to the old frame starts nothing: no link, no selection, no fold, no opened line, no drag of a table's
scrollbar and no Copy table, whether or not the row pressed has a link. The window losing focus cancels both as well,
since the release can then go to another window. A completed selection survives either while its rows stay the same. A
drag past the selection threshold, movement past the click jitter anywhere in the window or going inert cancels the
click. Going inert also ends the selection and the link's hover, which closes its display and withdraws its check; while
inert, a press or move that reaches the rows of the frame drawn before the veil starts no click, selection or hover, and
a repaint looks no hover up.

The terminal's file links take the row, byte range in the row's shown text and path as printed. They handle the check,
display, click, refusals, save, copy and status line. The display opens by the pointer.

A refused click holds its link back, web or file: no display opens for it and no new check starts until the pointer
reaches another link or leaves, the surface goes inert, or a redraw draws another link, or none, at its place (a row
rebuilt with other text ends the hold with the hover, and so does another row there with the same link, so a different
link drawn there is never held back), so a second click with the pointer still in place is refused again rather than
borrowing a display that reopened under it. Losing the hover with the pointer still inside the display's last drawn
bounds holds the link back the same way (R-8CCXS, R-5V0FF). A late display can land on a pointer that moved along the
link, and an approval card can take the hover inside a dismissed display's bounds. For web links and downloadable files,
advise enlarging the window on click only if the display was too tall beside its original pointer position
(`disclosure::too_tall_beside`). Otherwise advise moving the pointer away and hovering again (R-7RPY1, R-FAJVX). A click
on a file over the download limit stays silent.

A refusal takes the file status line's place. A newer file status (a save or copy starting or finishing) replaces the
refusal and ends the hold. While the hold lasts the explanation is raised above the approval cards through the layer
manager's refusal slot (R-FV5SS), sharing the terminal's handoff between the ordinary line and the raised copy, both set
in the transcript's terminal font and line height so raising it changes neither its look nor its wrapping; the hold also
keeps the display closed, so the raised line never covers it (R-2B4KQ). A new press in the transcript takes the
explanation down.

A web address opens as printed except for the disclosure and tunnel rules in R-99F5K. In the Mac app, hovering over a
loopback address (its parsed host in R-RN9SB's set, whether or not it can be tunneled) reads the session's tunnels
through the terminal's code. For a remote session the destination display shows the terminal's tunnel hint. No program
owns a transcript's clicks (R-VSRPH). A changed hint after a fresh read reopens the display with the new words, even for
the same link. Refuse either click with the terminal's explanation unless the display had been presented, fully visible
and uncovered, at the press. The terminal's click decision (R-SZ05K) sends a click with Cmd alone through the session's
tunnel, subject to consent, or refuses it when no tunnel can carry the address. The tunnel offer's length check and the
tunnel request both use the address as printed, the UTF-8 bytes a shell tab and the helm count, never its parsed
serialization, so encoding cannot move a link across the limit. Other clicks open the parsed serialization (R-MFT3Y)
through the app's browser opener. Other web addresses have no display. The tunnel notice sits under the links' message
line in the transcript's top overlay, hidden while the surface is inert.

enforced_by: test:tests.rs::a_printed_web_address_opens_on_click,
test:tests.rs::a_file_preview_held_back_over_a_moved_pointer_still_fits,
test:tests.rs::a_click_after_escape_closed_the_file_preview_says_to_hover_again,
test:tests.rs::a_recording_copies_only_what_it_discloses,
test:tests.rs::a_label_discloses_its_escaped_target_without_opening_it,
test:tests.rs::opening_and_closing_a_line_hold_back_the_link_under_the_pointer,
test:tests/work.rs::toggling_a_group_holds_back_the_link_it_moves,
test:tests/work.rs::showing_every_line_holds_back_the_link_that_takes_its_place,
test:tests/bottom.rs::a_link_lifted_by_output_loses_its_press_and_the_next_one_gets_the_hover,
test:tests/bottom.rs::a_heading_that_moves_while_pressed_does_not_open,
test:tests/bottom.rs::opening_a_thought_holds_back_the_link_it_lifts,
test:tests/bottom.rs::a_frame_that_changes_nothing_moves_nothing,
test:tests/tables.rs::rows_without_links_work_until_they_are_hidden,
test:tests/tables.rs::a_press_is_not_for_the_same_link_in_another_row,
test:tests/reach.rs::a_row_that_leaves_reach_takes_its_hover_and_press_along,
test:tests/reach.rs::rows_that_come_into_reach_ask_about_no_file,
test:tests.rs::a_printed_url_keeps_its_underscores_on_click,
test:tests.rs::only_plain_paths_shorten_and_later_links_keep_their_positions,
test:view.rs::attachment_links_require_the_entire_filename, test:view.rs::an_opened_recording_keeps_its_whole_path,
test:tests.rs::a_shortened_path_discloses_before_its_first_check, test:tests.rs::only_whole_disclosed_targets_link,
test:tests.rs::a_cut_drawer_copies_its_whole_line_and_offers_no_links,
test:tests.rs::markdown_styles_do_not_cut_web_addresses_or_paths_short,
test:tests.rs::a_cmd_click_needs_the_whole_unescaped_markdown_address,
test:tests.rs::a_remote_loopback_address_offers_a_tunnel_and_a_plain_click_opens_it_here,
test:tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:tests.rs::changing_control_mid_click_cannot_join_two_clicks_into_a_tunnel,
test:tests.rs::another_press_anywhere_ends_the_transcript_click_and_drag,
test:tests.rs::an_open_display_takes_the_new_hint_when_the_tunnels_are_read_again,
test:tests.rs::the_tunnel_notice_is_not_drawn_while_the_view_is_inert,
test:tests.rs::an_open_link_display_closes_when_the_view_goes_inert,
test:tests.rs::a_selection_goes_when_the_view_goes_inert,
test:tests.rs::a_drag_on_the_frame_before_the_veil_selects_nothing,
test:tests.rs::a_local_sessions_loopback_address_gets_no_hover_and_no_tunnel,
test:tests.rs::a_hovered_path_shows_the_file_display_once_the_host_vouches_for_it,
test:tests.rs::a_click_on_a_checked_path_saves_the_disclosed_file,
test:tests.rs::a_link_inside_escaped_text_stays_escaped_and_plain,
test:tests.rs::a_tunnel_at_the_printed_byte_limit_needs_the_whole_encoded_display,
test:tests.rs::a_shorter_serialization_cannot_qualify_an_overlong_link_for_a_tunnel,
test:tests.rs::a_refused_loopback_address_stays_held_back_under_a_still_pointer,
test:tests.rs::a_newer_file_status_replaces_a_link_refusal, test:tests/tables.rs::a_panned_link_waits_for_the_pointer,
test:tests/tables.rs::a_link_a_wider_pane_moves_waits_for_the_pointer,
test:tests.rs::a_refused_file_click_is_refused_again_for_the_same_reason,
test:tests/tables.rs::a_press_ends_when_its_table_is_panned,
test:tests/tables.rs::a_link_moved_by_a_heading_waits_for_the_pointer,
test:tests/tables.rs::a_table_elsewhere_leaves_a_link_alone,
test:tests/tables.rs::a_shrinking_table_disturbs_nothing_below, test:tests/tables.rs::columns_hold_still_under_a_press,
test:tests/tables.rs::a_row_that_lifts_a_pressed_link_frees_the_columns,
test:tests.rs::a_file_display_drawn_over_its_pointer_is_held_back_and_a_click_explains_why,
test:tests.rs::a_link_refusal_is_raised_above_an_approval_card_while_the_link_is_held_back,
test:tests.rs::the_link_hover_follows_rows_that_move_under_a_still_pointer,
test:tests.rs::the_link_hover_follows_rows_the_wheel_moves_under_a_still_pointer,
test:tests.rs::a_link_the_wheel_brings_under_a_still_pointer_gains_the_hover,
test:tests.rs::output_moves_another_link_under_a_still_pointer_after_a_key_press,
test:tests.rs::a_refusal_hold_ends_when_its_row_is_rebuilt_with_another_link,
test:tests.rs::moving_straight_to_another_copy_of_an_address_moves_its_display,
test:tests.rs::moving_straight_to_another_copy_of_an_address_shows_its_own_display_after_the_first_was_dismissed,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::switching_to_a_shell_tab_cancels_a_transcript_link_press,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_late_press_on_a_hidden_transcript_leaves_the_selection_alone
