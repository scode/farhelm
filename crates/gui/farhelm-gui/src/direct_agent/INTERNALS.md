# Direct-agent surface: internals

Rules for changing the direct-agent surface: what Escape and Ctrl+C take back, how folds persist, how the transcript
follows its newest rows and how much of it is kept, where focus goes and how the keyboard scrolls, which keys answer a
permission request, how attachments reach a prompt, how a draft outlives the view, what a copy holds, and how a row's
links are found and followed.

## Summary

**Prompts**

- R-DBDAA: Beyond R-ATSYP, once past the guard and active dictation (R-Y35VV), a fresh Escape from a permission answer
  returns to the active form field or draft without answering or stopping. Otherwise a fresh press of Escape puts an
  open form away, then takes back the user's newest prompt still on its way if it waits (locally during a clear) or
  stops its turn if it runs. Skip take-backs already requested on this attachment. Otherwise retract the newest queued
  prompt shown, restoring it on confirmation. With none, stop what is shown, the turn of a prompt on its way to the
  agent (one the supervisor echoed included), or else manual compaction (R-KYVNC), then the open turn, or with no turn a
  permission request or a pending change (a stale press is a no-op). Ctrl+C clears draft text first and otherwise stops
  the manual compaction or turn, except while a blocking form waits. While Replace holds the editor read-only (R-DEXZZ),
  Ctrl+C on Linux or Cmd+C on Mac still copies a selection. With no selection Ctrl+C does nothing over draft text and
  keeps the same stop behavior in an empty editor. Up and Down skip history. A stop names its target at once, even
  before the turn's start (detail). After a reconnect use those targets only for the note (R-A70GF). While disconnected
  the editor keeps Escape aimed at stopping work and explains why neither key could stop it (R-ATSYP). See detail for
  matching reused numbers, requests and pending changes. Match a prompt to the open turn by membership in the complete
  record for steerable turns, otherwise by the newest sent entry, even if the row was cut.

**The transcript**

- R-Z072P: Skip leading unquoted blank prose lines (empty or ASCII spaces after layout) outside tables and fenced code
  as each reply grows. Keep indentation, interior and trailing blank lines. The first retained row gets the bullet and
  any age. Without one, draw neither and still count the reply for grouping and turn completion.
- R-W4Y0S: Manual folds, full-body expansion and lines opened to their full text survive updates and reattachment.
  Another agent's transcript starts with none of them. A growing line closes unless its new text already has an open
  fold. Identical lines share a fold. Work-group folds, exploration-group folds, drawer folds and full-body folds are
  stored apart, and closing the outer row leaves the rest untouched. Exploration folds follow surviving calls, and work
  folds surviving calls and thoughts, across appends, trims and snapshot cuts, even once a Restart separator is gone.
  Conflicting choices split a group. Match thoughts by item ID, even with the start of the turn missing. A settled
  form's row (R-YC4WY) keeps its fold by its form.
- R-Q76YA: Bottom-align short transcripts above the prompt with a non-interactive leading gap (`max(0, V - H)` for
  viewport height V and content height H, vanishing on overflow without placing rows above offset zero, counted once in
  row layout). Follow newest rows via explicit state (bottom/clamp/End/pill/send/`/clear` sets, upward scroll clears). A
  press that can select text pauses following in an overflowing transcript without marking new output seen or showing
  the pill. With following off, preserve the reader's row, offer `↓ Latest` above the bottom (2 px allowance) and count
  appended rows on `↓ N new lines`, excluding replacements, withdrawals, folds, expansion, regrouping, work-group label
  changes and turn settlement (gaps in detail). Opening a work group, or opening an exploration group, drawer or full
  body inside one, suspends following, keeps a short transcript bottom-aligned, keeps the rows above the newly shown
  ones in place through overflow as far as the scroll bounds allow, and keeps a clamp or a short transcript from
  resuming it, until the user closes the work group or goes to the newest rows. When rows get another height, because
  the pane's width, the text size, a table's columns or a wait line under a prompt changed, keep the first surviving
  readable logical row below any pinned heading at its pixel inset where possible. Count logical rows within a reply
  separately. Reclassification, delimiter removal, wrapping and sticking are not new output. Panning never sets
  following. Leaving out the call a settled form came from (R-YC4WY) is not new output either.
- R-9AFFA: Trim oldest items to three-quarters past 8192 items or 2 MiB (keeping the newest, the item that only refusals
  of this viewer's input follow, and, while startup output shows, a bounded number of the run's first startup notices,
  excluding waiting permission requests). Count rows lost from the two-level grouped layout, never a header that
  survives, and prune both group folds with the members they are on. A closed work group is one row whose contents are
  not laid out. Rebuild rows on generation bumps, reusing unchanged index entries. A work-group header is the same row
  only while everything it says is the same. Clock ticks leave generation and row identity alone. Reflow, clock updates
  and appends below leave the selection intact unless a folded row's cut moves into selected text. Keep the visible end
  with the height. An append to the last selected row preserves the span if item identity, displayed text through the
  end, cell boundaries and both character boundaries remain intact. Replacement or withdrawal still invalidates it even
  when spelled identically. Other edits through the last selected row drop it except a reworded work-group heading above
  it (R-NZ6AQ). Keep each row's exact height from frame to frame, apart from its content and from what is drawn, and
  measure it again only once something it depends on may have changed (detail). While assistive technology is not active
  (`!window.is_a11y_active()`) and no test driver looks (`!window.driver_enabled()`), leave out the rows, except a
  table's heading, that are out of reach and whose height is known, with blank space of exactly that height in their
  place. Within reach are one view's height beyond the view and whatever a pane that gets higher or wider could show in
  the same frame, so that no frame shows that space (detail). Panning redraws without rebuilding row content. Keep
  sparse rows sparse, bound per-table adaptive sizing evidence and live rescoring (retaining no `ShapedLine` per cell,
  zero rescoring on clock/spinner ticks), and retire horizontal and sizing state with its table occurrence (dropping
  stale evidence on replacement, eviction or metric change). A waiting form is held apart from the items too, and a trim
  never touches it. Ignore stale or repeated text revisions and retire replaced row and table state (withdrawal limits
  below). Subagent updates alone leave the row cache intact.

**Focus**

- R-40VYY: Focus on the surface's handle forwards to the prompt editor (or the transcript scroll stop once closed); an
  inert surface keeps none. With a form in the editor's place (R-YC4WY), it goes to the editor until the user takes the
  form up, then to the form. A return from an approval follows R-EN4P4 if the prior control disappears.
- R-7Q1B1: With the slash menu closed, Tab from the editor reaches the permission answers first, even on macOS. Tab
  selects nothing. The request's Copy button stays outside the scrolling details, between them and the answers in
  forward Tab order where buttons are stops. In the answers Up and Down select, focus and reveal an option (endpoints in
  detail). Transcript, permission details, the upload strip, the missing-file reminder (R-A70GF), the escaped copy of a
  draft (R-67S0N) and a closed surface's read-only draft (R-F8PMQ) each have a named scroll stop; Shift+Tab from the
  editor reaches the transcript (even with the slash menu open), passing the button to the newest rows when shown where
  buttons are stops. The transcript's scrollbar and a wide table's side arrows take no focus. Shift+PageUp/PageDown
  scroll from the editor. Fold rows, group headers, body toggles, link labels, shortened paths and the surface handle
  are not tab stops. Overflowing answers scroll from their buttons even while busy. Only fully visible, presented
  options can answer. The controls of a reply table in view, and a focused one until focus leaves it, come before the
  transcript in forward Tab order and hand focus back to it when they disappear, and a table's stop splits its axes
  (R-2ZY9Q). An open form (R-YC4WY) is one more named stop that scrolls, with its steps, text field and buttons as
  ordinary stops. Page Up, Page Down, Home and End scroll the upload strip from Copy and Dismiss (R-4QMTF). Queue adds
  one stop after the editor and answers during a steerable turn. A consequential review opens with focus in its
  scrolling body. While Replace's inline YOLO confirmation waits, its status row's Cancel button adds one stop in the
  prompt area before the draft's attachment chips and read-only editor (or after an open form when a form stands in the
  editor's place, R-DEXZZ).

**The slash-command menu**

- R-51AQN: Compact needs live support and an explicit choice or the exact bare command after presentation for this
  draft. An early Enter only reveals it. Beyond R-QHC43, Enter without a menu follows the draft (typed, picked or a
  returned or dictated message). Only Escape drops unwritten picks on close. Open the never-focus menu on one-line `/`
  edits, running a picked setting command or Enter on a matching fragment after dismissal without Escape. A message
  opens no menu until its first word is edited, including leading whitespace, a word extension or an identical paste
  over it. Enter on typed bare `/model` or `/effort`, trailing spaces included, requests choices even after Escape. Keep
  the draft and explain missing choices, a waiting blocking form or too little room (history and presentation limits in
  detail). Freeze rows except one late batch of agent commands. If that batch introduces a `/permission` collision,
  insert Farhelm's `/permission` before Clear. Preserve the highlight, including no highlight, when the batch arrives.
  Keep origin marks, headers, pills and accessible prefixes. Agent command hover help explains the action first, then
  shows the escaped name and description as far as the window's height allows. Wrap the highlighted agent command to at
  most eight lines and keep the others on one. A highlight that moves rows changes click placement. Highlight the pick,
  nothing if absent. With no pick, prefer exact match, current choice or first row. Leave a bare `/` unhighlighted if
  Clear comes first. One check covers Enter, Tab and clicks (visibility, 400 ms and early keys in detail). Refuse
  withdrawn rows. The menu delays forms (R-YC4WY). Escape cancels dictation first. Built-ins never queue. Show
  host-accepted selections on the strip. Freeze separate current and selection marks in the menu, including their
  accessible names. Explain an idle pick's lifetime in both choice menus and the strip's accessible description (phase
  conditions in detail). Outside composition, plain Page Up and Page Down from the editor scroll an overflowing choice
  menu with a note without moving the highlight. An unverified pair never settles a setting on reconnect. Clicks and
  `/clear` require the conversation shown uncovered. `/clear` keeps chips. For live permissions require a fresh
  activation of a fully visible, unchanged offer. Where the foot fits with a row, show the key hint under R-P8XKC and
  how many lines remain out of view below. Count agent commands at one line and permission disclosures in full. Omit the
  foot if a permission choice or a restoring `/clear` fits in full only without it. Refuse clears and setting
  submissions locally while a blocking form waits (R-P8XKC). While a model or effort change is unanswered, also show
  this viewer's escaped input refusal beside the editor without attribution unless a permission answer is in flight. If
  the setting wait ends without the requested value while scrolled up and no refusal shows, warn of uncertainty and
  point to the bottom. Keep the reader's place and clear either copy on reconnect.

**Keys, attachments, drafts and copy**

- R-K1HWE: Beyond R-N40W8, when the permission bar and form are both visible, only the focused one gets the key. Check
  presentation and answers separately. Take plain answer letters and digits only with focus on the permission answers.
  Enter answers only on the button selected with Up or Down while it still has focus. Start with no selection and clear
  it on blur, draft edit or send, cover, inactivity, hiding, reconnect or request change. Show the arrow hint only in
  the answers with the slash menu closed. Keep Alt or Option plus a digit from chat. Check all answer keys against the
  executor clock's 400 ms guard. Ignore repeats, IME composition, and plain answer letters and digits without native key
  identity (mapping, cover, inactivity and hide resets in detail). Keys and clicks require a wholly visible, presented
  option in an uncovered, active window, and permission options plus form Submit/Decline/Cancel buttons set
  `Button::first_click_only(true)` (with `click_count <= 1` in their capture press checks) while form navigation stays
  fast. A key scrolls to a hidden answer without taking it. Draw the answer buttons busy and hide the line of keys while
  `ask_ready` refuses; an approval card puts its reason there (detail). What sends or refuses a form (R-YC4WY) keeps the
  same guard, and before the user takes the form up, everything that could be typing goes to the editor (detail). While
  `dock_ready` refuses, draw those actions busy and hide the key hint. On a live form that isn't sending, explain a
  waiting approval card there, in hover help and in spoken names. The form's hint follows focus and the count of lines
  below stays visible (R-YC4WY). Restarting the guard never repeats the scroll to a selected option. Both guards redraw
  at expiry and a cover cancels even a pending presentation. A consequential answer requires an explicit choice or text
  and then the guarded Submit button on a separate review showing every field, option and description beside the
  answers. Offer only actions the form accepts.
- R-1S9PD: Each draft has 32 attachment slots shared across chips and in-flight uploads, including uploads started
  before the user left and came back. Only the kept draft's ordinary uploads can follow it to another chat (R-6YTCT).
  Refuse over-budget offers whole before upload, keep refusals beside prompt notes, and send only finished chips' paths.
  On closed surfaces refuse new offers before upload and say nothing was attached and why. The draft's chips (file
  uploads admitted before closure that finish after it included; a dictated recording waits instead, R-27FD6) stay
  visible and removable beside the closed line unless inert (detail). A history walk keeps each upload and its slot with
  its receiving draft, even if that draft moves into history, except that a voice upload whose owning draft is still in
  history when it finishes makes no chip there and stays on the saved-recording bar instead (R-27FD6). While Replace
  holds a live editor read-only (R-DEXZZ), visibly refuse new drops, file and image pastes and Paste via file upload
  before upload. Keep the draft's chips, including ordinary files that finish meanwhile, visible and unavailable for
  removal but keyboard-reachable. If a recording finishes uploading, keep it locally (R-27FD6). When removal is
  possible, only the × removes a chip. Hovering its name shows the whole escaped name.
- R-F8PMQ: The editor's draft, chips and recordings are kept per UI session and session key, with what the draft is
  (R-51AQN), and a view made again opens on them with the caret visible at the draft's end, including after Restart or
  replacement by another chat. A new agent drops delivered history and form answers. A terminal taking over drops the
  chat's drafts and recovery copies too. On exit keep the draft text available to copy under the same session key. A
  history walk skips entries with neither nonblank text nor restorable chips. Each choice carries its own chips and
  recordings. Keep the set-aside draft's selections for stepping back out (R-ATSYP). Moving the caret or selecting text
  alone keeps the walk open. Editing the shown choice, including adding or removing a chip, ends the walk. The kept
  draft is the whole draft set aside, never the entry shown, and leaving a walk without restoring it saves a non-empty
  set-aside draft to the session's prompt history, kept alongside the outbox (R-A70GF) for the UI session. What the user
  filled into a waiting form (R-YC4WY) is kept beside it, for that form only. Check all sessions for unfinished input
  under R-WP6AH, excluding history alone. Merge undelivered prompts into history by ID after the prompt last seen when
  settled. Up collapses adjacent identical recall choices (missing rows, replay and list limits in detail). Actions a
  reconnect cut off and the note about them (R-A70GF) stay in the same store until the agent changes or the UI session
  ends, so a view made again shows the note without parking the set (R-CZFGC). Keep a form submission in place until it
  settles. Otherwise offer the oldest blocking question first, then the oldest optional one. Restore a displaced
  optional draft minimized. When Replace locks the editor (R-DEXZZ), step out of any history walk to the set-aside draft
  without adding it to history. Disable walking until the editor unlocks. Keep a recalled agent prompt's source through
  edits and remounts. Clearing text even with files attached starts human input. Undoing that clear restores the source.
  Removing the last file from a file-only draft starts fresh.
- R-2TX7X: What a form asks, holds and may send (R-YC4WY) is a model without GPUI (`question.rs`), which guesses nothing
  about how fields relate and tells no answer from an empty one. It trims surrounding whitespace from numbers and
  formatted text before validation, review and submission. Whitespace alone there means no answer. Plain text stays as
  typed. A write-in replaces the listed option in the same field. Consequential requests have no defaults and require an
  answer to every field. The view alone decides when a key or click may send.
- R-04EA0: Track the instruction dictation inserts as a byte range of the draft or recalled entry it belongs to. An edit
  that touches it drops the range for good, and other edits, including escaping a first word ahead of it (R-3K9DF), move
  it (detail).
- R-NZ6AQ: Select displayed text between character boundaries and copy its escaped spelling through a tracked clipboard
  write. On a Mac copy from anywhere in the surface unless a drawn, focused editor has its own selection. Select
  displayed text in a folded row by character. Omit the clipped tail and the pane's cut mark. Keep shortened paths as
  shown. Work-group headings select and copy as one full summary. Never include hidden bodies. Select and copy the
  displayed text without separate status or time labels, including on settled forms. Work-group counts remain part of
  the summary. Copy the selected portions of the first and last cells and all explicit cells between them in reading
  order, including those outside the viewport. Inside one cell copy only the selected text (R-Z6HX9). Drop selection on
  a replacement snapshot, fold, unfold, address reveal, going inert or edits through the last selected row, with two
  exceptions. Keep it when a work-group header above it changes summary. An append to the last selected row preserves
  the span if item identity, displayed text through the end, cell boundaries and both character boundaries remain
  intact. Replacement or withdrawal still invalidates it even when spelled identically. Reflow, clock updates and
  appends below leave the selection intact unless a folded row's cut moves into selected text. Copy table writes the
  complete retained table including headings without metadata through the same tracked writer, and its button says
  `✓ Copied` for 1.5 seconds without changing width. Ignore clicks on vanished tables or hidden or inert surfaces. A
  settled form's row (R-YC4WY) copies as any other, and an open form's text field has its own selection. A waiting
  permission request's Copy takes its raw text instead (R-N40W8).

**Links**

- R-NFHM0: Beyond R-Z6HX9/R-99F5K, match links across styled host text (excluding recording headers, escapes, ambiguous
  fragments, anything that may continue past a cut in a shortened diff or patch line, anything touching a shortened path
  or a label that opens a line and every link in a cut folded row) via painted `TextProbe` layout. Require a whole
  attachment path and a whole disclosed target except for a Markdown path's `:line` suffix. A differing Markdown label
  qualifies only with one entire strict printed HTTP(S) destination in the original bounded row, both label and target
  unshortened, unambiguous and clear of escapes. Only the first undisturbed primary click in a series acts on that
  occurrence under R-99F5K. Right press opens only that occurrence's menu. Require a separate visible command press or
  ordered key activation once its first valid frame is shown. Cancel pending activation on dismissal or invalidation.
  Recheck the occurrence and presentation before copying or opening. If the destination cannot fit, expose it accessibly
  and require both the warning and Copy link visible and uncovered. Allow only that copy, or nothing if those cannot
  fit. A reveal belongs to that occurrence alone, separate from line folds. A link moved under the pointer by revealing
  an address or toggling a line, any drawer or a work/exploration group header gets no hover, check or click until the
  pointer moves. Opening directly requires an undisturbed primary press/release on the same link with any required
  disclosure presented. A clamped self-covering display is held back like a terminal's (R-8CCXS), and a refused click's
  explanation is raised above approval cards while its link is held back (cancellation, hold and tunnel rules in
  detail). Within tables recognize across styles only inside one cell, applying length limits to the original line.
  Never link an altered target or fragment. Only linked text gets a link probe. Selection may use the same painted
  layout for all visible selectable text. Drop it when no longer painted. Use clipped probes and require the whole
  target in view. Discard stale hits, checks and presses on pan, reflow, replacement or withdrawal. Apply the toggle
  hold to links moved under the pointer by table layout or pan, keeping ordinary vertical scroll hover refresh. When the
  gap above a short transcript changes (R-Q76YA), drop a link press under way, a click that would open or close a line,
  a drawer or a group, and a hover whose link left the pointer, but arm no hold: a link that new output brings under a
  still pointer gets its hover.

## Rules

### R-DBDAA: What Escape and Ctrl+C take back

While voice dictation is active (opening or listening), Escape cancels it before the editor can retract a prompt or stop
a turn (R-Y35VV, R-X7RG1).

The editor's keys keep their usual guards and menu priority (R-REG31, R-51AQN). The held prompts Escape reads are the
snapshot's `queued_prompts` without the steers the agent has accepted, replaced whole by each live queue update, which
the supervisor sends for every change to its queue, a prompt it sends to the agent included, ahead of that prompt's
`UserPrompt` (R-6A50T, R-ACCKR). No `UserPrompt` takes a held prompt off the list by its text, so neither a load's
replay nor a launch prompt sent directly can make the view read that queue as emptier than it is. A steer the agent
accepted can't be taken back (R-HCKBW). Escape passes it by, and a stop that named it goes on as a stop of the turn it
joined.

From a focused permission answer a fresh Escape returns to the active form field or draft without acting on the request,
form, queue or turn. In the editor each press of Escape does the first of these that the frame on screen showed,
whatever the editor holds. The draft stays as it is.

1. Put an open form away (R-YC4WY).
2. Take back the user's newest prompt still on its way. If the app holds it for a clear, take it back locally. Otherwise
   name it to the supervisor to take it back if queued or stop its turn if running.
3. Ask the supervisor to retract the newest queued prompt shown by its prompt ID, only if it still waits.
4. Target the displayed manual compaction by request ID first (R-KYVNC), even if a turn overlaps it. Otherwise stop the
   turn, or with no turn open the permission request shown, or else the pending change that the activity line names
   (R-F20D9). A change that can't be given up (R-ZE9PQ) sends nothing, and the line then names the way out at once.

A press whose target has since gone, or that a prompt queued or sent since that frame has overtaken, does nothing and is
never reinterpreted as the next step. Ctrl+C never retracts, refuses a request or gives up on a change. Each retraction,
draft clear or stop needs a fresh press; ordinary copying, menu handling and typing are unchanged. The editor keeps
every Escape it acts on, a stale press and a held repeat included, but an idle one, with nothing shown to take back or
stop, goes on to close a tooltip or put focus help away (R-X7RG1, R-MJM9P). While covered or cut off nothing can be
stopped. Escape still puts an open form away or stays with a waiting prompt. The editor also keeps a fresh Escape aimed
at stopping work while disconnected. For either stop key show the offline warning in R-ATSYP. `Answer →`, `Minimize` and
`Stop turn` beside a form's line take Escape as the editor does.

Skip prompts already asked for on this attachment, whether on their way or shown queued. One press never repeats a
request. A queue update naming the retracted prompt confirms the take-back to each viewer that asked. Even if two
viewers asked for the same prompt, the supervisor removes it only once. A viewer that didn't ask restores nothing. If
the prompt went to the agent instead, nothing comes back either. R-A70GF governs restoring the prompt, keeping its text
beside a draft and settling a request cut off by a reconnect. On the new attachment a prompt still waiting can be asked
for again, since the first press may never have reached the host.

Escape, Ctrl+C and Stop turn go by the frame on screen (R-TS3VJ), and each stop names what that frame showed, so that
one that arrives late ends nothing newer (R-HCKBW). What a frame showed counts for its own connection only, since turn
numbers can start again, and is forgotten whenever the conversation is covered, inert, out of view or cut off from its
stream. Only the meaning of each key, without a target, survives for the offline warning. If the link drops while the
conversation is out of view or inert, take that meaning from the work it then holds. A press before the next live frame
is on screen does nothing. A closed, inert, retired or catching-up surface cannot send.

Across a reconnect, what a stop or a take-back named is used only to decide whether to leave a note (R-A70GF), never to
send anything. Since numbers can start again, a turn is then matched by its number and its start time, a permission
request by its whole content except the time, and a pending change by its kind under the same or a higher ID (R-ZE9PQ).
An accepted steer joins the open turn without another start. On reconnect match a sent prompt to a steerable turn by its
recorded turn number. Other agents use the newest sent prompt in acceptance order. Use the complete record, since the
snapshot may have dropped the transcript row. Ctrl+C leaves explicit Queue submissions alone.

A turn can be running before the viewer hears of its start. A prompt on its way to the agent, the user's own or one the
supervisor echoed even during startup, is therefore stopped by the prompt's ID at once. Input on one attachment stays in
order. A replay has no ID (R-QEZRK) and never arms a stop. One of the user's own that is bound for the queue comes after
an echoed one or an earlier one that went straight to the agent, whose turn it will wait behind. Ctrl+C stops that turn
and leaves the queue alone. If the supervisor queued the prompt Ctrl+C named, the stop ends the older turn that the
frame showed, if still open. With no such prompt, or on a second press for the same one with a turn or, for Escape, a
permission request or a pending change shown, the stop names what is shown. Stop turn names the manual compaction or
turn that its line was drawn for, and a click that began over an earlier frame does nothing.

A stop counts as user input (R-KAMR0, R-8XZ82) even when it changes nothing. There is no retry on a later event or
attachment.

While Replace holds the editor read-only (R-DEXZZ), leave copying a selection to Kit. With text and no selection, Ctrl+C
does nothing. A blocked clear must never turn into a stop. With no text, keep the usual stop rules, including the
blocking form exception below. Up and Down cannot walk history (R-F8PMQ).

While a blocking form waits (R-YC4WY), open or put away, and even if a permission request waits as well, Ctrl+C clears
editable draft text and sends or arms no stop. A stop would withdraw the question, which nobody means by the key that
clears a draft. Escape gets there one visible step at a time. The Stop turn button beside the form's line stops the turn
at once. An optional question left on the line changes neither shortcut in the editor.

enforced_by: test:tests/accepted.rs::the_first_press_stops_the_turn_past_an_accepted_steer,
test:tests/accepted.rs::escape_still_takes_back_a_queued_message_beside_an_accepted_one,
test:tests/accepted.rs::acceptance_ends_a_take_back_that_came_too_late,
test:tests/accepted.rs::a_stop_that_named_a_steer_goes_on_after_acceptance,
test:tests/stopping.rs::escape_reaches_idle_with_nothing_typed,
test:tests.rs::replace_allows_stopping_from_an_empty_editor,
test:tests.rs::replace_keeps_the_draft_copyable_without_sending_or_stopping,
test:tests/action_notes.rs::offline_stop_respects_editor_priority,
test:tests/action_notes.rs::offline_stop_follows_work_that_changed_out_of_view,
test:tests/action_notes.rs::offline_escape_counts_a_change_that_waited_out_of_view,
test:tests/questions.rs::an_optional_question_leaves_stop_keys_alone,
test:tests/action_notes.rs::a_stop_follows_a_steer_past_a_later_send,
test:tests.rs::tab_to_answers_enables_shortcuts_and_escape_returns_to_chat,
test:tests/action_notes.rs::stops_follow_the_target_across_both_kinds_of_break,
test:tests/action_notes.rs::a_take_back_reports_delivery_without_stopping_again,
test:tests/action_notes.rs::prompt_stops_use_the_newest_sent_record,
test:tests/action_notes.rs::a_prompt_stop_can_still_name_the_older_turn,
test:tests/action_notes.rs::a_queue_report_does_not_settle_a_prompt_stop,
test:tests/action_notes.rs::a_retraction_does_not_settle_the_older_turns_stop,
test:tests/action_notes.rs::the_replacement_can_report_delivery,
test:tests/action_notes.rs::stopping_the_same_prompt_twice_says_it_once,
test:tests/action_notes.rs::several_take_backs_share_one_note,
test:tests/clear_hold.rs::escape_takes_back_only_the_newest_message_held_for_clear,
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
test:tests.rs::ctrl_c_leaves_a_prompt_that_waits_by_then_in_the_queue,
test:tests.rs::a_take_back_before_the_queue_listing_can_be_asked_again_after_takeover,
test:tests/stopping.rs::escape_reaches_idle_over_a_chip, test:tests.rs::a_retracted_prompt_returns_with_its_attachments,
test:tests.rs::a_retraction_meets_a_draft_typed_meanwhile,
test:tests.rs::a_retraction_beside_a_draft_keeps_the_files_in_order,
test:tests.rs::files_added_meanwhile_keep_a_retraction_out_of_the_editor,
test:tests.rs::a_cut_off_retraction_that_may_have_gone_is_named_not_put_back,
test:tests.rs::a_prompt_still_on_its_way_holds_no_second_stop_back, test:tests.rs::a_refused_prompt_comes_back_at_once,
test:tests.rs::a_cut_off_retraction_settles_by_id,
test:tests.rs::fresh_presses_skip_prompts_already_asked_for_on_this_attachment,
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
test:tests.rs::a_launch_prompt_can_be_stopped_before_its_turn_starts,
test:tests.rs::a_startup_interrupt_never_stops_a_queued_prompt_that_takes_over,
test:tests.rs::a_startup_interrupt_never_stops_a_prompt_on_its_way_that_takes_over,
test:tests.rs::a_replayed_prompt_cannot_arm_a_stop, test:tests.rs::a_new_submission_survives_a_startup_interrupt,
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
test:transcript.rs::a_tilde_fence_keeps_blank_lines_and_pipe_tables_literal,
test:transcript.rs::padding_alone_finishes_without_a_row, test:transcript.rs::padding_alone_separates_work_groups,
test:tests/tables.rs::a_table_after_reply_padding_counts_only_its_heading_until_the_first_value

### R-W4Y0S: Folds are the user's

All of these choices belong to one agent. Even the same item ID in another agent's transcript starts afresh.

Beyond R-P2FZ3, key each tool or thought drawer and its full-body choice by the supervisor's ID (R-5B6V2). Preserve the
choice on a replacement or replay, including one that omits the start of a turn or restores it after a cut. A thought
outside a turn has the same guarantee. Even identical text in another item gets its own choice. After lost output, a
tool that shows under a new ID loses its choice, and two calls under one ID share a choice.

Key a recording's fold (R-MQKCY) by its attachment's host path. Every upload gets a path of its own (R-YWXPG), so the
choice holds across a rebuild. Two prompts that carry the same file open together.

Remember full-body expansion separately under the same drawer identity. Closing a drawer, updating its content or
rebuilding from a snapshot leaves that choice alone. Grouping is a layout of the flat items. Keep a manual group choice
by its members' stream IDs, independently of their drawer choices. A growing group keeps its choice, and even one
surviving member carries it through regrouping, a local trim or a snapshot cut. A merge never hides a manually opened
drawer or group. Split at conflicting choices. A group toggle acts on the clicked group even where R-5B6V2 allows a
shared ID. Across a snapshot, match repeated IDs from the newest end.

Keep a work group's choice (R-P2FZ3) the same way but in a store of its own, on every member: each by its stream ID. The
same call can be in a group of each level with opposite choices, and closing the outer one must not touch the inner one.
A member that joins takes the choice, and any surviving member carries it through a trim and a snapshot's rebuild,
including one that no longer holds the Restart separator between two runs. Two stretches that a cut or a vanished item
brings together stay two groups if the user chose differently for them. Which group the user is reading (R-Q76YA) is
kept on its members too. Nothing here outlives the view.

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
test:transcript.rs::a_thought_keeps_its_choice_by_id_across_cuts,
test:transcript.rs::a_refusal_inside_a_thought_moves_no_later_choice,
test:transcript.rs::a_start_only_the_trim_dropped_keeps_the_choices,
test:transcript/work.rs::a_choice_follows_a_thought_after_a_cut,
test:transcript.rs::a_thought_fold_survives_a_rebuild_after_a_restart_reuses_its_turn_number,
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

Following is an explicit state, not a reading of the scroll position. Reaching the bottom sets it (a wheel, the
scrollbar or the scroll keys stopping within a 2 px rounding allowance of it, End), and so do the pill, sending a prompt
and sending `/clear` (whether or not the supervisor then refuses the clear); so does finding the offset exactly at the
bottom, where a fold or a resize clamps a reader who was just above it, since they then see the newest row. Any upward
scroll the user makes clears it, however small, so a gentle scroll up is never snapped back. The user's scrolling is
told from the frame's own by comparing the offset at each draw with where the last frame left it, recorded after GPUI's
clamp and scroll to the bottom, so a fold's clamp, a resize or a trim never reads as the user scrolling. The offset
compared is clamped to the top first: GPUI's wheel handler leaves a turn unclamped until the next layout, so an upward
wheel over a transcript too short to scroll would otherwise read as a scroll up though nothing moved. While following,
the transcript is scrolled to its bottom on every frame, not only when rows are added, so a streaming reply that grows
its last row by wrapping stays in view. Otherwise output never moves the reader.

The exception is a press that can select text. Until release or cancellation, an overflowing transcript keeps the
reader's row in place so the selection stays on the text under the pointer. Skip both scrolling to the bottom and
marking new output seen. A short transcript still lifts. The press alone leaves the following state unchanged, so
following resumes on release or cancellation if still set. If the user scrolls up meanwhile, following clears and the
count includes lines that arrived during the press. Keep the pill hidden while following, even during the press. With
following off, show it as `↓ Latest` whenever the reader is more than 2 px above the bottom and there are no new lines.
With new lines, show the count instead (`↓ 1 new line` or `↓ N new lines`). An inert surface shows neither pill nor
scrollbar.

Opening a work group, or an exploration group, drawer or full body inside one, clears following too. The user opened it
to read it, and following would scroll it away with the next output. The rows above the newly shown ones, a clicked
header included, stay at their pixel inset where the transcript is tall enough. A body toggle that moves to the other
end of the body is never what is held: the first line that `… N more lines` was hiding takes that control's place, and
if a call's new state moves the toggle while it is the reader's row, the body line next to it holds the place. While
everything still fits, the transcript stays at the bottom, so what opens and what arrives lift them. The first row that
doesn't fit leaves the offset at zero, as near to their old place as the scroll bounds permit, and from there they stay
where they are. From the opening on the model knows which work group is being read, by its members and any that join
them (`Transcript::inspecting`), and for as long being found exactly at the bottom sets nothing: the open work can end
there, or the whole transcript can fit. Only going to the newest rows resumes following: End on the transcript's or a
table's stop, the pill, sending, `/clear`, or a scroll down that reaches the bottom. The group stays open then. The
editor's End stays the editor's. Closing the work group, or losing its last member to a trim or a snapshot, ends the
reading, and the rule for the exact bottom applies again. Closing something inside it doesn't. Rows that arrive below
work the user is reading are new unless they are in sight, which only the finished layout can say, so the pill waits a
frame for it.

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

When rows get another height, because the pane's width, the text size, a table's columns or a wait line under a prompt
changed, keep the first surviving readable logical row below any pinned heading at its pixel inset where possible. Count
logical rows within a reply separately. Reclassification, delimiter removal, wrapping, sticking and a wait line are not
new output. Panning never sets following.

A replacement or withdrawal changes the count like a fold. Keep surviving items' row anchors, shifting slots on
withdrawal as on a trim. Across replay, match replies and thoughts to the last draw by item ID. If nothing matches, a
reattach that first reports ready can move the reader's rows by the hidden startup notices' height.

A snapshot's rebuild counts its rows afresh, and a reattach's snapshot can bring back rows a trim dropped, which the
trimmed count already holds. So the count is rebased as the snapshot is applied, not at the next draw: the rows counted
as new just before the snapshot are still counted after it. The view goes on receiving output while it is not drawn (a
shell tab or another session in front), and a snapshot can share a delivery with the output before it, so a rebase at
the draw would drop whatever arrived since the last one. Accepted gap: rows that arrive while detached and come back in
the snapshot cannot be told from the rest of it, so they go uncounted.

A form's row (R-YC4WY) counts as one new row. The call it came from can leave its own row at the same moment or later,
when it completes with nothing to say, on its own or out of a group. That change of layout counts as nothing and keeps
the reader's row in place, as a regrouping does.

enforced_by: test:tests/waits.rs::a_line_out_of_view_moves_no_reader_and_is_no_output,
test:tests/bottom.rs::opening_and_closing_an_inner_drawer_keeps_the_work_under_inspection,
test:tests/bottom.rs::grabbing_the_slider_at_the_bottom_keeps_work_under_inspection,
test:tests/bottom.rs::a_one_line_transcript_can_drag_back_to_the_end,
test:tests/bottom.rs::activating_latest_returns_focus_to_the_editor,
test:tests.rs::scrolling_up_during_a_drag_counts_all_the_new_lines,
test:tests/reach.rs::a_drag_keeps_the_selected_rows_drawn_until_release,
test:tests/bottom.rs::expanding_command_output_at_the_bottom_keeps_the_start_in_sight,
test:tests/bottom.rs::finishing_an_expanded_command_preserves_the_visible_output,
test:transcript.rs::a_command_finishing_keeps_the_body_as_the_toggle_changes_ends,
test:transcript.rs::a_late_failure_keeps_the_reader_in_or_below_the_preview,
test:tests/bottom.rs::a_short_conversation_stands_on_the_prompt_until_it_fills_the_pane,
test:tests/tables.rs::a_rewritten_table_and_a_withdrawal_match_a_fresh_view,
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

Keep the slot and latest revision of each retained reply and thought. A cut can leave a first revision greater than one.
Ignore stale or repeated revisions. On withdrawal keep only the ID and revision for up to 8192 recent withdrawals on
this attachment. Rebuild the index on replay. A replacement gets a new occurrence so no table can inherit the previous
text's column measurements or pan. Reparse Markdown and tables and recompute the affected heights and accessible
sentences, including those outside the viewport. Rebuild work groups across a withdrawal.

While startup output shows (R-20EX4), a trim keeps the current run's checkout-preparation notices however old, up to the
bound a supervisor's snapshot keeps ahead of the newest events (64 notices, 128 KiB, R-ZE9PQ), and drops the oldest of
the other items instead. A viewer attached when a `session/load` replay begins gets a snapshot holding only those
notices, the replay then arrives live, and a start that fails after it arrives as a live phase change with no new
snapshot, so the model's trim is the one bound that could otherwise lose what says why the start failed. The notices are
all after the last Restart separator, so no separator goes while an earlier run's notice above it stays. Accepted gap:
the cut's marker stays above the first row, a trim's as a snapshot's (R-6A50T puts the notices ahead of a starting or
failed snapshot's newest events), so it stands above the kept notices while what went lies below them.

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
retained items per change, not one per call or per frame. Every fold and every event except a live update to the session
metadata or subagent list bumps the row generation. Reuse sentences and link targets for unchanged entries at the same
index. A completed delimiter can also change the preceding row. Panning redraws without rebuilding row content. Keep
sparse rows sparse and retire horizontal and sizing state with its table occurrence.

Drop the selection on edits through its last row, since its indices could then name other rows. A work group's header
above it can change with every call without moving anything, so keep the selection across a change to that summary. An
append to the last selected row preserves the span if item identity, displayed text through the end, cell boundaries and
both character boundaries remain intact. Replacement or withdrawal still invalidates it even when spelled identically.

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
redraws the visible values without bumping `Transcript::generation` or changing row identity. Reflow, clock updates and
appends below leave the selection intact unless a folded row's cut moves into selected text.

Keep the visible end of a folded title with its measured height, even out of view. Refresh it when the cut can move,
including when time changes width. Paint and copy agree without laying out rows on pointer movement or Copy. Keep only
the text offset for the cut. A wider time can take room from a title even when the row stays one line high.

Where every row is follows from the rows' heights, and those are kept from frame to frame (`Geometry`) so that it can be
told without laying a row out. A height is measured once and holds until something it depends on changes: what the row
says or how it is folded, whether it ends a prompt's band, the pane's width, the text size, the display's scale, the
columns or the indentation of its table, the number of characters in the time beside it, or whether a wait line stands
under it (R-P2FZ3) and how many characters its time has. Panning, a selection, a hover, a pulse and a tick that changes
no such number measure nothing. Keep heights as whole numbers of the display's own pixels, which is how GPUI lays rows
out, so that adding them up drifts at no display scale. The gap above a short transcript (R-Q76YA) is part of every
place, once. Keep nothing of a finished frame's layout, no GPUI `LayoutId` in particular. In debug builds every row that
is drawn checks its height and its place.

A model change keeps the heights of the rows at the beginning and at the end that are the same rows saying the same, and
measures those in between. That also goes for a trim, a replacing snapshot and `/clear`, which usually leave neither end
as it was, except that the line saying that earlier transcript isn't shown can keep its height. Nothing looks for other
rows that stayed. A view that is made again starts without any height. A height never passes to another row with the
same text, index or length.

A row is left out of a frame when it is out of reach, prose and a table's body alike. A table's tools, heading and
scrollbar are always drawn, in view or not, and no other row can have a Tab stop, so a focused one is always there in
its place (R-7Q1B1). One element with the exact height of the rows it stands for takes their place. It draws nothing,
has no meaning to a screen reader and takes no pointer event. Leave a row out only if its height is known. That makes
the first frame of a snapshot, and one after a new text size, display scale or column width, draw every row it has no
height for. Only the first frame of a pane with another width goes by the old width's heights, and only for rows out of
view (below).

Choose the rows before layout around the place the frame holds still. Use the end while following unless a press that
can select text holds the reader's place. In that case, as when following is off, use the reader's row and its inset
(R-Q76YA). Everything that moves the transcript (the wheel, the scrollbar, the scroll keys, End, a focus reveal) sets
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

Which times are about to get another number of characters, and which wait lines are about to show, is kept by when they
will (`Clocks`), and so is whether the view needs the ages' clock, the one-second clock or neither (R-S3PJN). While the
model stays the same, a frame on which nothing is due goes through no timed row for either. Read all of them again after
a model change, when the wall clock was set back, and when the stream comes or goes, since work still open shows no time
without one. Do the same when wait lines may show again or no longer may, since nothing is scheduled for them while they
may not. When a time changes next is said beside the function that formats it, so the two can't disagree.

A waiting form (R-YC4WY) is no item either. The model keeps each one whole, in the order they came, until it is settled
or a snapshot leaves it out. The settled form's row is an ordinary item and goes with a trim as any other does.

Keep the subagent list apart from the transcript too. A live update or a snapshot replaces the whole list. A change
there alone never invalidates transcript rows, breaks a work group, or ends the thinking indication.

enforced_by: test:tests/geometry.rs::a_wait_line_is_measured_when_it_comes_and_gets_wider,
test:tests/questions.rs::history_never_brings_a_form_back,
test:tests/tables.rs::a_rewritten_table_and_a_withdrawal_match_a_fresh_view,
test:transcript.rs::the_model_drops_its_oldest_items_past_its_bounds_and_says_so,
test:transcript.rs::a_trim_keeps_the_reply_above_a_refusal,
test:transcript/work.rs::a_cut_through_a_group_counts_only_what_left,
test:transcript/work.rs::a_group_folds_to_one_row_and_opens_to_its_drawers,
test:tests/work.rs::a_late_failure_changes_the_heading_and_drops_its_selection,
test:tests.rs::a_clock_tick_preserves_the_selection_without_copying_times,
test:tests.rs::ready_regrouping_and_a_partial_group_trim_keep_the_reader_in_place,
test:transcript.rs::a_trim_keeps_the_current_runs_startup_notices_while_they_show,
test:tests.rs::a_selection_goes_when_the_rows_above_it_change,
test:tests.rs::a_waiting_request_keeps_its_whole_action_past_the_item_bound,
test:tests.rs::a_waiting_request_keeps_its_whole_action_past_the_byte_bound,
test:transcript.rs::a_resolution_releases_its_requests_record,
test:transcript.rs::a_new_runs_request_shows_none_of_an_earlier_runs_call_under_its_id,
test:tests.rs::a_resolution_in_the_background_releases_the_bars_drawing,
test:transcript.rs::text_slots_follow_trims_and_withdrawals,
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
test:tests/reach.rs::a_drag_keeps_the_selected_rows_drawn_until_release,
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
on: the options, the text field of a step without options, or the review's Submit. On a consequential review it goes to
the body instead (R-K1HWE). When the form goes, whoever settled it, focus that was in it goes back to the editor.
Minimize does the same. A form that only opened by itself leaves the editor focused, so home is still the editor.

During a return from an approval card or its dialog, follow R-EN4P4 if a focused control disappears, including on the
first frame back. A draft may have gained an attachment by then. Give the coordinator that frame to choose the neutral
destination before forwarding focus to the editor.

enforced_by: test:tests/questions.rs::a_question_is_answered_in_the_editors_place,
test:tests/questions.rs::choosing_the_session_returns_to_choices_after_editing_optional_text,
test:tests/questions.rs::the_next_form_follows_the_one_just_answered,
test:tests.rs::a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends,
test:tests.rs::a_failed_setup_replaces_the_editor_and_keeps_the_waiting_prompts,
test:tests.rs::a_file_finishing_after_a_failed_setup_shows_a_removable_chip_beside_the_failed_line,
test:tests.rs::a_closed_surfaces_chips_are_hidden_while_it_is_inert, review

### R-7Q1B1: Keyboard scrolling

Permission details have no focusable content. The upload strip keeps its named stop beside its Dismiss button and the
Copy button of an uploaded path, and Page Up, Page Down, Home and End scroll it from those (R-4QMTF). Put the prompt
settings' shared stop immediately before Transcript when available (R-QHC43). Keep the named Transcript stop even with
controls inside. In forward Tab order put the controls of the reply tables in view in reading order before Transcript,
with a named stop for each overflowing one (R-2ZY9Q) and a Copy table button for each complete one. A table is in view
while any part of it is. A focused control stays a stop until focus leaves it, even once its table is out of view.
Scrolling the transcript brings the others into the order. Reveal keyboard focus clear of sticky content. Return to
Transcript if the focused table control disappears and the surface still owns focus. Omit these stops and controls while
inert. "Permission details" scrolls the title and details together, leaving the answers in place. That way the user can
read the whole request before answering, even when the editor and its warnings leave room for only part of it. Copy
stands outside the scrolling details and stays in view (R-N40W8).

When shrinking the details still leaves too many answers to fit, the buttons scroll in their own region
(`focus::scroll_region` with `scroll_from_controls`). Start a new request at the top. Tab and Shift+Tab reveal the
focused button (R-4XB1H). Page Up, Page Down, Home and End scroll from it, without another stop (R-4QMTF, R-HHRNV). Keep
those buttons focusable for scrolling on a non-inert surface even while an answer is in flight, with a second answer
disabled. Tab never selects an answer. With focus in the answers, a fresh plain Up or Down selects the previous or next
option from the focused button, moves focus to it and scrolls it into view. Stop at either end, so Up on the first
button selects it and Down there selects the second if there is one. A key targeting an option even partly out of view
scrolls to it without answering. Neither a click nor a key can answer until the whole option has been presented in view
(R-K1HWE).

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

The missing-file reminder is a stop whenever it is drawn on a surface that is not inert, short text included, so
wrapping never moves the Tab order. It gives up height before a request's details or an open form does, down to one
line. With neither up it leaves the transcript a compact line (17 px) and the slash menu its least room (R-51AQN), down
to one line. Where even that line doesn't leave so much, the transcript yields before the draft or Queue does.

GPUI orders tab stops as they are drawn. From the prompt editor, Shift+Tab (repeated as needed) passes any attachment
buttons, Replace's Cancel button while YOLO confirmation waits, the "Missing attachments" stop while that reminder shows
(R-A70GF), any permission answers and the request's Copy button where buttons are in the tab order, then the "Permission
details" stop when a request is pending, the voice indicator's controls while it shows, the upload strip's buttons and
stop while they show, and the button to the newest rows while it shows (R-Q76YA) where buttons are stops, before
reaching "Transcript". This works even with the slash-command menu open. Plain Tab from the editor then completes the
highlighted row (R-Y35VV, R-51AQN). With several permission choices listed, it completes only one the user picked. With
the menu closed and no composition in progress, plain Tab from the editor visibly focuses the first answer on an
uncovered permission bar, even on macOS and during the answer guard. This is local to the chat. Further presses walk the
answers, then continue past the editor so Tab cannot trap the user in the bar. With no answers, or after the last one,
go to Queue when shown, then to the named scroll stop for the escaped copy of the draft (R-67S0N) when shown, otherwise
to whatever the window draws next. Return focus to the editor on Queue or when a focused Queue disappears at turn end.

In forward Tab order put Replace's Cancel button in `prompt_area` before the read-only editor and its attachment chips.
The chips keep their Tab stops even while unavailable (`.busy(true)`) so the keyboard can still scroll `chip_list`
(R-1S9PD). When an engaged form takes the editor's place, put Cancel after the form. Activating Cancel returns focus to
the editor or the engaged form. If Cancel disappears while focused, follow R-40VYY to recover focus (R-8GH0R). On a
closed session focus goes to the transcript. An inert view keeps no focus.

The ordinary handoffs when Queue, Replace’s Cancel or the permission request’s Copy disappears yield to R-EN4P4 during a
return from an approval (R-40VYY).

On a closed surface the read-only draft is a named stop whenever it is drawn, short text included. It comes after the
attachment chips and before Copy draft. An inert surface draws neither.

The surface's own focus handle is the programmatic home that R-40VYY hands on to the editor. Making it a tab stop would
hand Shift+Tab straight back to the editor and trap it there.

From the editor, Shift+PageUp and Shift+PageDown scroll the transcript as they scroll a terminal's scrollback, so a
keyboard user can read back without leaving the prompt. Drawer folds, work-group headers, the exploration group headers
inside them, the `… N more lines` and `… N earlier lines` expansion and collapse controls and the lines a link label or
shortened path opens are click-only, with hover help. Making each a tab stop could put hundreds of stops between the
editor and the rest of the window. The transcript's scrollbar and the arrows at a wide table's ends take no focus either
(R-0X2W3).

The scrolling part of an open form (R-YC4WY) is a stop named "Question" or "Review answers". Its options are not stops
of their own: the arrows move among them, as in a list, so a long list isn't a long walk. Its steps, text field, `Edit`
and the buttons under it are. Page Up, Page Down, Home and End scroll it from any of them, except the keys a text field
uses itself (R-4QMTF). It never takes more than 84 percent of what the prompt strip leaves of the pane, and its buttons
and what is wrong stay below the part that scrolls. The transcript is still reached with Shift+Tab.

On a consequential review, put focus on the scrolling part so an extra Enter after the last step can't grant anything.
Submit stays reachable by Tab. The pinned subagent rows introduce no new tab stops.

enforced_by: test:tests/draft_kind.rs::an_ended_draft_scrolls_and_copies_the_original_text,
test:tests/bottom.rs::activating_latest_returns_focus_to_the_editor,
test:tests/tables.rs::table_arrows_pan_without_taking_focus,
test:tests/bottom.rs::transcript_scrollbar_tracks_user_scrolling_without_taking_focus,
test:tests.rs::permission_copy_stays_beside_the_scrolling_details,
test:tests.rs::permission_copy_returns_focus_when_the_request_changes,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_yolo_cancel_from_chat,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_yolo_cancel_after_form,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_yolo_row_cancel_restores_chat,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_yolo_cancel_loses_its_chat,
test:tests/questions.rs::consent_requires_a_choice_and_an_explicit_submit, test:tests.rs::queue_is_a_busy_turn_action,
test:tests.rs::a_closed_surfaces_chips_are_hidden_while_it_is_inert,
test:tests/questions.rs::the_buttons_stay_in_view_whatever_the_form_holds,
test:tests/questions.rs::a_text_box_that_takes_focus_is_in_view,
test:tests/questions.rs::a_held_space_leaves_the_options_where_they_are,
test:tests/questions.rs::the_page_keys_scroll_the_form_from_its_controls,
test:tests.rs::tab_reaches_the_transcript_and_the_scroll_keys_scroll_it,
test:tests.rs::tab_to_answers_enables_shortcuts_and_escape_returns_to_chat,
test:tests/strip.rs::the_strip_keeps_transcript_next_to_the_editor,
test:tests.rs::ask_arrows_reveal_the_pick_and_enter_checks_it_after_reconnect_and_resize,
test:tests.rs::focused_ask_buttons_reveal_before_answering_and_stay_scrollable_while_busy,
test:tests.rs::an_overflowing_upload_strip_is_a_named_tab_stop_the_scroll_keys_scroll,
test:tests.rs::dismiss_leaves_the_upload_and_returns_to_the_editor,
test:tests.rs::a_new_upload_failure_scrolls_into_view_in_a_full_strip,
test:tests.rs::missing_file_names_wrap_until_the_pane_is_full,
test:tests.rs::a_long_reminder_leaves_a_reply_and_the_menu_beside_a_recording_or_uploads,
test:tests.rs::a_long_reminder_gives_its_height_to_a_request,
test:tests.rs::a_long_reminder_never_pushes_the_draft_or_queue_out,
test:tests/questions.rs::a_long_draft_and_reminder_leave_queue_in_view,
test:tests.rs::the_upload_strip_is_no_tab_stop_while_the_view_is_inert,
test:tests.rs::shift_tab_passes_the_permission_details_and_the_upload_strip_on_its_way_to_the_transcript,
test:tests.rs::shift_tab_passes_recording_controls_before_the_upload_strip,
test:tests.rs::the_ask_bar_shows_the_whole_call_it_asks_about,
test:tests.rs::a_reader_scrolled_up_stays_put_and_the_pill_counts_what_arrived,
test:tests.rs::tab_completes_the_open_menus_row_and_shift_tab_still_reaches_the_transcript,
test:tests/tables.rs::the_keyboard_reaches_and_pans_a_wide_table,
test:tests/tables.rs::tab_skips_tables_above_the_reader_in_both_directions,
test:tests/tables.rs::shift_tab_reaches_the_table_end_just_revealed,
test:tests/tables.rs::restricted_tab_skips_copy_table_but_reaches_the_pan_stop,
test:tests/tables.rs::a_focused_copy_button_survives_scrolling_but_not_withdrawal,
test:tests/tables.rs::reaching_a_table_from_the_editor_keeps_the_readers_place,
test:tests/tables.rs::focus_returns_to_the_transcript_when_a_table_fits,
test:tests/draft_kind.rs::the_whole_draft_is_readable_beside_a_request,
test:tests/tables.rs::an_inert_table_has_no_controls, test:tests/reach.rs::leaving_out_rows_shows_in_nothing

### R-51AQN: The slash-command menu's lifecycle

Offer bare /compact as a separate action where supported. Run it only on an explicit interactive choice. Leave ordinary
prompts literal. Require an idle conversation without pending settings, requests, forms, messages, attachments,
recording or other work. Accept an explicit pick or Enter on exactly /compact after the choice is visible. No trailing
spaces. Do not run automatically.

For Compact the presentation check takes precedence over default highlights and early keys. Require the current draft
and connection. A partial match needs a deliberate choice. Pasting does not authorize a command. Keep a withdrawn pick
distinct from agent text. Observe R-KYVNC on refusal, acceptance and reconnect.

For permission choices these checks override the ordinary early-key, oversized-row and offscreen exceptions below. Match
the whole immutable offer including binding, timing, risk and evidence. A change never redirects a pick. Enter on closed
or restored text first reveals the menu. Require the same draft and complete selected row in the presented and drawn
frames. Even after arrows, reveal a clipped choice without applying it. Never save a key to activate later or honor
repeats. The strip checks its presented highlight independently of placement. Tab writes the escaped label while
retaining the picked native identity. The command word alone selects no permission.

Keep the draft's meaning beside its text (R-F8PMQ).

- **Typed.** Without the menu Enter reads the text (R-P8XKC). Farhelm wins ties.
- **Picked.** An arrow or click picks a row. Plain Tab picks and writes it, caret after it (R-3K9DF). Record its
  identity (built-in, raw agent name or setting and choice IDs) and whether written. Enter runs it even after dismissal.
- **Message.** Send recalled, returned and taken-back prompts as shown. Include voice preambles supplying the first word
  even beside spaces (R-27FD6). No menu opens.

Edits reset to typed and the default highlight. Tab-completed agent commands allow argument edits without opening
built-in choices. Completed built-ins allow only trailing spaces except Compact, which allows none. Editing either name
ends the pick. Any edit ends a choice. A message stays one until its first word changes, leading whitespace included.
Extending a word without whitespace or pasting over it, even identically, counts.

Escape closes the menu, dropping only unwritten picks. During dictation it cancels that instead (R-Y35VV). Respect the
half-second guard (R-REG31). Outside presses, Ctrl+C, history, a new attachment's snapshot or an inert, hidden, closed
or Replace-locked editor (R-DEXZZ) close the menu but keep picks (R-F20D9).

Open on user edits of one-line drafts starting with `/`, never restoration. Enter reopens without sending if a typed
fragment still matches after a close without Escape, there's room and no blocking form waits. Include unfinished values
such as `/model p`. Except for Compact and permission changes, whole offered commands and resolved choices take one
Enter. A typed bare `/model` or `/effort` with optional trailing spaces is complete. With the menu closed, Enter on
either requests choices even after Escape. Running a picked setting command also requests choices. Neither sends
anything. Keep the draft and explain a blocking form, missing setting or choices, or (outside a history walk) too little
room before filling anything. Otherwise fill in the command and open its choices. During a history walk fill only,
without opening choices. Carry the gesture's mark (R-35JH4).

Cap the never-focus popover (R-RWZ0K, R-9B0KF) above activity, request and editor together (R-JARBF, R-N40W8). Shift+Tab
reaches the transcript without closing. Clicking refocuses the editor (R-7Q1B1, R-J71VR). Hover shades a row without
moving the highlight (R-9GM3R).

Omit unavailable live settings per R-QHC43 before freezing commands, choices, order, current marks and selection marks
per opening. Append late commands once to an empty agent section. If they introduce a permission collision, insert
Farhelm's permission command before Clear. Keep the highlight, including no highlight. Typing filters. During
composition keep prior rows but run nothing. If nothing matches, close and try fresh rows if the edit or fill permits
opening.

Highlight the pick by identity, nothing if absent. Without a pick prefer exact name (Farhelm first), current choice,
then first row. If Clear comes first, leave a bare `/` without a highlight so Enter cannot clear by default. Match
escaped IDs too. Arrows precede history and skip unseen additions. Scroll to highlights on opening, movement and edits.
When a choice menu with a note overflows, plain Page Up and Page Down from the focused editor outside composition scroll
the menu without changing the highlight. This lets a keyboard user read the whole note even where only one row fits.
Shift+Page Up and Shift+Page Down still page the transcript.

Compute width for up to 512 entries (R-44AXK). Use R-48XTJ's marks (Terminal and “Agent” until listed) in highlighted
ink when selected, otherwise harness colors for agents (R-AVK7G, R-KZ1EX). Headers never highlight. Choices omit origin
labels.

Give each agent command paragraph hover help (R-VVCRW, R-95RYK). Say what clicking does first so even a very long
description leaves that visible. Then show the full command and its description, if any, both escaped and clipped only
by the window's height (R-AVV1M).

Wrap the highlighted agent command within the command text column up to `TOOLTIP_MAX_LINES` (eight lines). Keep the
other agent commands on one line. In both cases cut excess text with an ellipsis and keep the origin pill whole
(R-QHC43). Moving the highlight can move the rows, which counts as a change of placement for clicks.

Enter, Tab and clicks share one check (R-G9KB0, R-TS3VJ, R-YT23K).

- Require this opening, draft, attachment and row shown and drawn, highlighted for keys, wholly visible (top edge for
  oversized rows). Keys honor ordinary arrow picks even offscreen (R-P2EH0). On mismatch a key only scrolls. Before
  presentation for this draft, keys use their draw (R-5NHH8).
- Without room treat it as closed except for Escape. If shown without room, Enter follows the draft until shown open.
  After automatic closure or room loss, Enter waits for the menu to disappear even across edits.
- Clicks need the same row under the pointer through release, unchanged draft (Undo cancels), rows, placement and scroll
  since presentation, and 400 ms since the lower edge moved, even on return.
- If the agent no longer offers the command or choice, say so. Keep draft, pick and chips. A click picks before refusal.
  A default isn't a pick. Never substitute or send the fragment.

Queue follows the same draft and pick checks but accepts only messages. Only the host's metadata changes the settings
shown on the strip (R-F20D9). A menu highlight never does. Across a reconnect a pending choice counts as displayed for a
setting change (R-A70GF). An unverified display pair cannot settle one.

In `/model` and `/effort`, keep `current` on the confirmed values even while working. Mark the selection with a distinct
muted pill (`next turn`, `checking`, `unconfirmed` or `pending`). Give the pill a computed-width `flex_none()` slot
(R-44AXK) and include its status in the choice's accessible name (R-R6TZG).

When `selection_phase` is `next_start`, or a host omits the phase but shows a pending choice while idle, explain that an
idle pick applies to the next new turn and Restart or a successful `/clear` discards it. Use only session metadata to
decide this. Put the explanation in the strip's accessible description and a quiet note that scrolls with the rows in
both choice menus. Account for the note in layout without changing `child_indexes` or `MENU_MIN_ROOM`. Never select,
highlight or tab to it.

Below the scrolling rows, a menu's fixed foot holds its key hint (R-P8XKC) and how many lines are out of view below. The
count goes down as the user scrolls and is gone at the end. Leave the foot out where the room above the anchor can't
hold it and one row. Measure agent commands at one line and permission disclosures in full, regardless of the highlight.
A wrapped agent command taller than the room left follows the oversized-row exception. Leave the foot out if a
permission choice or a restoring `/clear` fits in full only without it. The foot changes neither `child_indexes` nor
`MENU_MIN_ROOM`.

Built-ins never queue. Require a live connection and ready agent. Otherwise explain and keep the draft. Turns allow
setting changes. Clicks and Farhelm's `/clear` require this connection's conversation shown without reconnect card or
inert veil. Apply R-QHC43. For `/clear`, ignore messages Escape targeted unless shown queued. On host refusal return
held prompts first (R-A70GF), then restore the typed or picked command beside chips (in history if walking history, text
is present or Replace holds the editor read-only, R-DEXZZ). `/clear` keeps chips and follows newest rows. Snapshots
alone never set following (R-Q76YA). Keep uncertain-send and upload notices apart across refreshes.

Forms arriving over the menu wait on the activity line (R-YC4WY). Typing `/` puts away automatically opened forms. While
a blocking one waits refuse `/clear`, `/model` and `/effort` locally, with or without a value. The host keeps its own
check (R-QHC43).

While a `/model` or `/effort` change is unanswered, show a refusal of this viewer's input (`InputRefused`) beside the
editor as well as in the transcript, unless a permission answer is on its way. The host doesn't say what the refusal
answered, so show its escaped words (R-67S0N, R-TVR0D) without attributing them to the setting change. While scrolled
up, if the wait ends without the session showing the requested value and no other refusal is showing, show a calm static
note beside the editor. Say that the change may not have gone through and point to the bottom of the conversation. On
reconnect, clear either setting refusal beside the editor so a stale copy cannot outlive its run or duplicate R-A70GF's
note. Leave the scroll position alone (R-Q76YA).

enforced_by: test:tests/slash_menu.rs::compact_arrow_waits_for_a_visible_highlight,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_requires_a_presented_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_is_not_a_default_on_a_fragment,
test:tests.rs::ime_upload_cancel_keeps_returned_clear_literal,
test:tests/questions.rs::a_blocking_form_keeps_typed_setting_values,
test:tests/slash_menu.rs::a_blocking_form_preserves_the_model_pick,
test:tests/action_notes.rs::a_setting_refusal_reaches_the_editor_without_moving_the_reader,
test:tests.rs::a_late_setting_refusal_keeps_dictation_advice,
test:tests/action_notes.rs::a_recording_keeps_the_unconfirmed_setting_note,
test:tests/action_notes.rs::a_setting_wait_can_end_out_of_sight,
test:tests/action_notes.rs::the_displayed_model_needs_no_hint_after_the_wait,
test:tests/action_notes.rs::refusal_text_survives_the_rebuilt_transcript,
test:tests/action_notes.rs::a_refusal_may_answer_a_permission,
test:tests/slash_menu.rs::a_permission_refusal_survives_a_new_run,
test:tests/slash_menu.rs::the_menu_foot_leaves_room_for_a_whole_row,
test:tests/slash_menu.rs::agent_command_help_names_the_action_before_the_escaped_command,
test:tests/slash_menu.rs::only_the_highlighted_agent_command_wraps,
test:tests/slash_menu.rs::a_click_waits_for_the_wrapped_highlight_to_be_shown,
test:tests/slash_menu.rs::the_bottom_command_scrolls_into_view_as_it_wraps,
test:tests/slash_menu.rs::an_oversized_agent_command_runs_on_the_first_enter,
test:tests/slash_menu.rs::the_menu_counts_down_to_the_last_line,
test:tests.rs::ime_upload_commit_edits_the_returned_word,
test:tests.rs::ime_upload_remount_drops_the_changed_command_pick,
test:tests.rs::ime_upload_interrupt_keeps_the_visible_suffix,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::permission_tab_never_adopts_a_new_revision,
test:tests.rs::replace_closes_the_menu_but_keeps_the_pick, test:tests.rs::replace_sends_a_refused_clear_to_history,
test:tests.rs::claude_launch_settings_stay_out_of_the_live_menu,
test:tests.rs::claude_late_commands_keep_clear_unselected,
test:tests.rs::a_clear_with_something_in_the_way_keeps_the_draft,
test:tests/draft_kind.rs::enter_requests_choices_even_after_escape,
test:tests/slash_menu.rs::a_request_for_choices_can_be_retried,
test:tests/slash_menu.rs::a_request_for_choices_waits_for_room,
test:tests.rs::a_saved_steer_can_come_back_beside_a_newer_draft,
test:tests/slash_menu.rs::the_open_menu_keeps_its_choices_and_current_mark,
test:tests/slash_menu.rs::the_menu_distinguishes_the_pick_from_the_current_choice,
test:tests/slash_menu.rs::a_short_menu_pages_the_note_from_the_editor,
test:tests/action_notes.rs::an_unverified_pick_does_not_settle_a_setting,
test:tests/slash_menu.rs::late_commands_fill_the_section_once,
test:tests/slash_menu.rs::the_whole_command_wins_over_a_longer_name,
test:tests/slash_menu.rs::clear_runs_before_its_first_menu_frame,
test:tests/slash_menu.rs::enter_waits_for_the_snapshot_to_close_the_menu_on_screen,
test:tests/slash_menu.rs::enter_waits_for_the_menu_to_disappear_on_screen,
test:tests/slash_menu.rs::enter_never_runs_a_default_that_only_just_fits,
test:tests/slash_menu.rs::a_withdrawn_default_keeps_the_fragment_and_files,
test:tests/slash_menu.rs::after_a_cover_only_a_fragment_reopens_the_menu,
test:tests/slash_menu.rs::a_waiting_form_blocks_reopening_after_a_cover,
test:tests/slash_menu.rs::a_fragment_after_a_cover_goes_as_text_without_room,
test:tests/slash_menu.rs::a_space_or_enter_opens_choices_that_arrived_after_the_menu,
test:tests/slash_menu.rs::a_new_filter_can_find_a_command_added_since_opening,
test:tests/slash_menu.rs::enter_waits_when_an_edit_and_room_loss_coincide,
test:tests/slash_menu.rs::a_menu_that_returns_at_another_height_waits_for_clicks,
test:tests/slash_menu.rs::the_last_committed_rows_stay_while_the_filter_is_composed,
test:tests/slash_menu.rs::an_edit_cannot_skip_the_wait_for_the_old_menu_to_leave,
test:tests/slash_menu.rs::a_relisted_pick_waits_while_the_menu_has_no_highlight,
test:tests/slash_menu.rs::a_refused_click_loses_the_arrows_offscreen_exception,
test:tests/draft_kind.rs::enter_follows_the_draft_across_edits_and_returns,
test:tests/draft_kind.rs::editing_a_fragment_ends_the_arrow_pick,
test:tests/draft_kind.rs::extending_a_completed_name_sends_the_new_word,
test:tests/draft_kind.rs::extending_a_completed_choice_sets_the_new_model,
test:tests/draft_kind.rs::enter_reopens_a_partial_command_after_an_outside_press,
test:tests/draft_kind.rs::enter_on_a_picked_setting_opens_its_choices,
test:tests/draft_kind.rs::enter_reopens_the_menu_over_a_restored_fragment,
test:tests/draft_kind.rs::a_late_list_keeps_the_existing_pick,
test:tests/draft_kind.rs::a_pick_waits_for_the_agent_to_list_it_again,
test:tests/draft_kind.rs::a_voice_preamble_after_spaces_is_a_message,
test:tests/draft_kind.rs::replay_escapes_only_the_slash_word,
test:tests/draft_kind.rs::editing_the_argument_of_a_recalled_model_sends_a_message,
test:tests/draft_kind.rs::a_refused_clear_returns_with_its_kind,
test:tests.rs::a_clear_steps_over_a_prompt_already_asked_to_stop,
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
test:tests.rs::a_refused_clear_keeps_the_draft_and_the_upload_warning,
test:tests.rs::a_hidden_agent_clear_never_runs_the_builtin, test:tests.rs::hidden_clear_history_returns_to_the_draft,
test:tests.rs::a_withdrawn_agent_clear_never_runs_the_builtin,
test:tests.rs::a_missing_agent_clear_never_submits_the_partial_draft,
test:tests.rs::a_withdrawn_agent_command_never_falls_back_to_clear, test:tests.rs::a_pick_survives_losing_the_link,
test:tests.rs::a_pick_over_a_fragment_survives_losing_the_link, test:tests.rs::escape_over_a_pick_is_still_a_dismissal,
test:tests.rs::a_completed_agent_clear_still_goes_to_the_agent_after_reconnect,
test:tests.rs::a_view_made_again_keeps_the_menus_pick,
test:tests.rs::escape_then_a_view_made_again_is_still_a_dismissal,
test:tests.rs::ctrl_c_leaves_no_pick_over_the_draft_it_empties,
test:tests.rs::a_history_walk_brings_the_pick_back_with_the_draft,
test:tests.rs::a_recalled_prompt_reading_like_the_draft_never_borrows_its_pick,
test:tests.rs::down_moves_over_the_rows_shown_not_a_list_shortened_since,
test:tests.rs::down_moves_over_the_shorter_list_once_it_is_shown,
test:tests.rs::after_refusing_an_arrow_onto_a_withdrawn_row_another_arrow_chooses_again,
test:tests.rs::down_skips_a_row_added_since_the_shown_frame,
test:tests.rs::a_stepped_onto_row_shown_again_is_an_ordinary_pick,
test:tests.rs::down_with_no_pick_starts_from_the_highlight_shown,
test:tests.rs::a_pick_withdrawn_before_it_was_shown_is_refused,
test:tests.rs::a_pick_seen_then_withdrawn_is_still_refused,
test:tests.rs::up_wraps_over_the_rows_shown_not_a_list_shortened_since,
test:tests.rs::an_unseen_live_pick_in_a_hidden_menu_is_no_withdrawn_pick,
test:tests.rs::a_new_view_keeps_a_pick_withdrawn_before_it_was_shown,
test:tests.rs::a_relisted_picks_note_ends_once_a_frame_shows_it_with_no_key,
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
test:tests.rs::a_change_of_current_model_does_not_redirect_enter,
test:tests.rs::reordering_commands_before_a_key_keeps_the_default,
test:tests.rs::undo_between_press_and_release_cancels_the_click,
test:tests.rs::escape_between_press_and_release_cancels_the_click,
test:tests.rs::an_ordinary_press_and_release_on_a_row_runs_it,
test:tests.rs::a_row_that_replaced_the_pressed_one_is_not_run,
test:tests.rs::a_click_on_a_withdrawn_row_never_reaches_clear,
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
test:tests.rs::a_completed_command_advertised_again_retires_the_refusal,
test:tests.rs::a_built_in_command_waits_for_a_ready_agent_with_a_note,
test:tests.rs::a_value_command_waits_for_a_ready_agent_rather_than_being_refused,
test:tests.rs::an_ordinary_reattach_keeps_a_scrolled_up_reader_where_they_were,
test:tests.rs::typing_after_a_completion_goes_on_after_it,
test:tests.rs::a_choice_typed_exactly_is_highlighted_over_a_longer_active_one,
test:tests.rs::ctrl_c_closes_the_menu_with_the_draft_it_clears,
test:tests.rs::a_short_window_shrinks_the_menu_rather_than_covering_the_request,
test:tests.rs::tab_writes_literal_command_names_and_escapes_choice_ids,
test:tests.rs::reused_choice_id_under_another_setting_requires_presentation,
test:tests.rs::a_withdrawn_row_never_moves_the_users_pick_onto_another,
test:tests.rs::a_withdrawn_default_model_never_sends_the_draft_or_file,
test:tests.rs::the_choice_tab_completes_is_the_one_enter_sends,
test:tests.rs::a_recalled_or_put_back_command_prompt_shows_the_agents_name_escaped,
test:tests.rs::a_recalled_prompt_keeps_the_users_joined_emoji_after_the_command,
test:tests.rs::a_put_back_prompt_keeps_the_users_joined_emoji_after_the_command,
test:tests.rs::a_cleared_draft_keeps_the_users_joined_emoji,
test:tests.rs::a_joined_emoji_in_replayed_history_survives_recall,
test:tests.rs::a_cut_back_old_recalled_prompt_with_a_hidden_argument_stays_a_prompt,
test:tests.rs::a_paste_into_an_old_recalled_prompts_hidden_argument_keeps_it_a_prompt,
test:tests.rs::a_choice_completed_by_tab_stays_the_pick_when_the_agent_withdraws_it,
test:tests.rs::an_agent_command_named_as_a_built_in_is_listed_and_sent_to_the_agent,
test:tests.rs::tab_then_enter_on_an_agent_command_does_what_a_click_on_it_does,
test:tests.rs::a_withdrawn_completed_agent_command_never_falls_back_to_clear,
test:tests.rs::a_view_made_again_keeps_what_tab_completed,
test:tests.rs::a_value_typed_after_the_agents_model_command_is_its_argument,
test:tests.rs::a_menu_reopened_over_a_completed_agent_command_keeps_it_picked,
test:tests.rs::a_hidden_menu_reopened_over_a_completed_agent_clear_sends_it,
test:tests.rs::a_pasted_argument_never_ends_the_pick_of_a_plainly_named_agent_command,
test:tests.rs::an_empty_paste_over_a_plain_agent_command_keeps_the_pick,
test:tests.rs::a_withdrawn_agent_command_named_like_a_choice_never_sets_the_model,
test:tests.rs::a_view_made_again_forgets_a_completion_the_user_replaced,
test:tests.rs::typed_or_pasted_text_naming_an_agent_command_goes_out_as_written,
test:tests.rs::a_recalled_literal_prompt_never_takes_a_lookalikes_raw_name,
test:tests.rs::a_paste_over_a_completed_agent_command_goes_out_as_written,
test:tests.rs::a_paste_from_another_program_over_a_written_name_ends_its_record,
test:tests.rs::a_recalled_agent_clear_stays_a_prompt,
test:tests.rs::a_recalled_agent_clear_the_agent_withdrew_still_goes_as_a_prompt,
test:tests.rs::a_typed_clear_cleared_and_recalled_still_runs_farhelms_clear,
test:tests.rs::an_agent_clear_put_back_after_a_reattach_stays_a_prompt,
test:tests.rs::typing_over_a_recalled_agent_clear_hands_it_to_farhelms_clear,
test:tests.rs::editing_after_a_recalled_withdrawn_command_keeps_the_menu_closed,
test:tests.rs::cancelled_composition_preserves_only_untouched_clear_messages,
test:tests.rs::committing_over_the_whole_message_replaces_the_command_name,
test:tests.rs::cancelling_over_one_of_two_identical_words_remembers_which,
test:tests.rs::empty_preedit_over_an_argument_keeps_the_returned_name_literal,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::composer_edit_after_empty_preedit_starts_at_the_caret,
test:tests.rs::a_put_back_agent_clear_stays_a_prompt_in_a_view_made_again,
test:tests.rs::the_not_ready_note_shows_beside_a_recovered_prompt_after_a_restart,
test:tests.rs::a_set_aside_completed_agent_command_keeps_its_record_in_the_history,
test:tests.rs::a_set_aside_typed_clear_still_runs_farhelms_clear

### R-K1HWE: Where the answer keys are read

These shortcuts answer requests only. Live permission settings have their own presentation and repeat guards (R-51AQN).

Beyond R-N40W8 and the GUI's R-AMSNJ, the surface's root `capture_key_down` reads `y`, `a`, `n` and the digits 1 to 9 as
permission shortcuts only while an answer button has focus. In the editor they type. Alt or Option with one of those
digits answers from the editor even with a draft. Show the corresponding keys for the current focus. An option past the
ninth has no number. The listener stops a key it takes so it never types. Kit's field binds none of them.

Only Up and Down in the focused answers select an option (R-7Q1B1). Enter answers only while that same button has focus
and the arrow selection still holds. Neither focusing a button nor submitting the editor selects anything. Show the
arrow and Enter hint only with focus on an answer and the slash menu closed. Space on a focused answer button, clicks
and direct shortcuts work without an arrow selection.

Check the 400 ms guard for answer keys and arrow selection. Measure it with `cx.background_executor().now()`, the clock
the tests advance, from uncovered presentation of the current request in an active window (`ticker::is_active`, never
the platform's flag, R-ARD2Y, R-SF45Q). Check composition too. Keys and clicks act only on that same connection,
request, action details and ordered choices, while the surface is live, not inert and not behind a focus-taking layer
(`layers::focus_layer_open`, so the slash menu, which never takes focus, does not count), no agent approval card is
waiting (`PendingApproval` in `session::current_store`; a standalone `Notice::LateAnswer` does not count) and the window
is active. Rebuild the option mapping and restart the 400 ms guard on any change to them. Losing any of those
conditions, or hiding the surface (`tab_hidden`, parking included), disarms the guard, each option's presentation and a
click begun before it, and clears the highlighted answer. The next uncovered frame shown in an active window starts the
guard over and presents each option again. Approval cards reach the view through the store, so `follow_store` disarms
the bar and any open form when the first card arrives and when the last one clears, even with no draw in between, and
asks for a redraw when a request or form waits. The bar's answer buttons are drawn busy and the line of keys is hidden,
its room kept, whenever `ask_ready` refuses. What refuses only one option or one key changes neither: a clipped option,
an option ID that another option shares, a composing input method. The look follows at the next draw, so every handler
still checks for itself. A card can wait for long with the bar in plain sight and the editor focused, so meanwhile the
line says why, as do the answer buttons' help and names. The editor and form keep their keys. A ticker deadline
(R-2HHWP) that starts with the guard and is cancelled with it asks for the draw that ends the pause; it decides nothing
about an answer. Identical uncovered redraws in an active window keep the guard, unless the draft is gone since the last
one: that restarts it and drops a click begun before it, but keeps what the user has already seen of the options.
Comparing draws sees every way the editor empties, because GPUI draws a changed window before it handles the next key. A
click doesn't draw first, so the check every answer passes also refuses while the draft is gone but no draw has seen it.
Refuse ambiguous or stale answers. A new or changed request starts without a highlight. A new connection clears it even
for an identical request. Clear it too when focus leaves the selected button or the user edits or sends a draft. The
time the supervisor observed the request is display metadata (R-6A50T). Omitting it to fit a snapshot changes neither
the answer target nor the options and must never move the highlight from Reject to Allow.

Key each answer button and its label by request presentation and option identity (R-SAMRN). Keep ambiguous duplicates
distinct and unanswerable. Help prefers below on hover and keyboard focus (R-RKT1Z).

Require the target button wholly visible, both in the options viewport and inside the window's visible area, and
presented in an uncovered, active view for all shortcuts above, a focused button's Enter or Space, and clicks. Check
again after scrolling, resize or reconnect, and after the bar was covered, its window inactive or its surface hidden. A
click on a clipped option cannot answer, even if the option scrolls into view before release. Consume an otherwise valid
answer key for a partly or wholly hidden option and scroll to it without answering. Where a narrow window cuts it off
(R-3WZ1J), scroll the main row sideways too. Show it in full if it fits. A taller option can be read by scrolling but
cannot be chosen until it fits. Require a fresh press after presentation. Scrolling alone changes neither the highlight
nor the guard. This exception to R-P2EH0 leaves slash-menu choices alone (R-51AQN).

From the permission answers Escape only returns to the active form field or draft (R-DBDAA). In the editor Escape's stop
is not an answer key and waits for no answer guard, but needs a fresh press and the request shown on this connection.
With no turn open it refuses no request while an agent approval card waits (R-WSGMQ). A stop of an open turn still goes
out then, and cancels what that turn has asked (R-HCKBW).

Only a fresh press answers or moves the highlighted answer. The listener reads the key-down's `is_held`. With focus in
the editor, an auto-repeat, Alt with a digit included, goes on to the editor unanswered. The `Submitted` event carries
the same flag for Enter, and a held Enter does nothing (R-9K1CK). In the editor Up and Down arrive as Kit's actions,
which run before any key listener (R-RP3S2), so the arrow hook reads the flag from the focus coordinator's record of the
key-down, made before any binding runs (R-7H6BW). In the editor the arrows never select a permission answer. With a
request waiting and an empty editor outside composition, the slash menu and a history walk, swallow held Up and Down
even during the guard so a repeat cannot start a history walk. The open slash menu, an existing history walk and caret
movement keep their usual repeats.

The held flag covers what the platform marks. On Wayland GPUI's own timer repeats a key the keyboard sent and marks each
repeat, and on macOS the flag is the event's own repeat mark. A single ASCII character an input method commits on
Wayland arrives instead as an unmodified key-down that is never marked held, so it cannot be told from a new press by
the flag. Such commits and GPUI's replays of held-back chord keys are the only key-downs in a real session that carry no
native key identity (`vendor/README.md`, "The patch layers", native-key), so a plain key without that identity never
answers. In the editor it types. Alt with a digit, Enter and clicks are unaffected, and a macOS input method's text goes
straight to the editor without reaching the listener. X11 never sets the flag. It is not built (R-XQ4XS), and building
it means revisiting this rule.

A form (R-YC4WY) reads its keys in the same `capture_key_down`, the editor's hooks and, once it has focus, its scrolling
body (`view/question_dock.rs`). When the permission bar and form are both visible, dispatch to the focused one only,
including the editor's usual delegation to an automatically opened form (R-Y35VV). Tab into the permission answers
leaves the form's field and partial answer intact. On Escape or answer restore focus only while the same field is still
current on the same form (R-N40W8, R-40VYY).

Keep presentation and answer checks separate for the bar and form. Submit, Decline and Cancel question check the same
clock, from the first uncovered frame shown in an active window, and need the same connection and the very form that
waits. Apply the same restart conditions to the form itself, except for the editor emptying. Restart after a reconnect
that shows the form again, and when the form changes between its steps and its review, where the button in that place
means something else. A press counts only if the button was usable when it began and its `click_count` is at most 1;
both permission option buttons (`ask_bar`) and form Submit, Decline and Cancel buttons (`act_button_with`) also set
`Button::first_click_only(true)` so later clicks of a double-click neither answer nor move focus on Linux. Arrows,
options, steps, Minimize and Stop turn wait for nothing and keep accepting rapid clicks: none of them answers.

Show only actions the form accepts. A submit-only request has neither Decline nor Cancel, and minimizing never answers
it. When the answer could grant access, show the whole scope on the review, including every field, option and
description beside what will be sent. Even a one-field form needs this step. Only an explicit press on Submit or
activation of that focused button can send. Enter from the review body does nothing.

The bar and form share `AnswerGuard`. Measure from presentation before setting the `ticker::after` redraw deadline, or
the redraw can come too early. On cover, `follow_dock` disarms even a frame waiting for presentation so it can't start
the guard or scroll to a stale tab. While `dock_ready` refuses, `act_button_with` draws the actions busy (R-7Q1B1) and
`DOCK_KEYS_ID` keeps its size. Only while an approval card waits on a live form that isn't sending, overlay
`DOCK_BLOCKED_ID` on the hint as status text and give the same reason in the buttons' tooltips and after each label in
`Button::accessible_name`. Leave the hint's part of the slot blank for every other refusal, including sending or
disconnect with an approval card waiting. The count of lines below (R-YC4WY) stays.

A form's key hint follows R-YC4WY. A guard that starts over does not scroll the form again.

A form that opened by itself leaves focus in the editor, which stays laid out at no height so the platform's input
method keeps its target. It is taken up by an arrow, Tab unless it reaches uncovered permission answers, a click in it,
or focus arriving in it, and by Enter, Space or a digit only after the guard. Judge that at the key, not at the last
frame, since a second letter can come before the frame that shows the first. A held key, a digit without a native key
identity and marked text are typing. Whatever ends up in the editor puts the form away at the next frame, so nothing
typed is ever out of sight.

enforced_by: test:tests/questions.rs::what_ends_the_wait_needs_a_whole_click_after_the_guard,
test:tests/questions.rs::form_keys_follow_focus, test:tests/questions.rs::form_marks_remaining_lines_even_while_busy,
test:tests/questions.rs::a_selected_option_is_revealed_once_per_step,
test:tests.rs::permission_copy_works_while_answers_are_blocked,
test:tests/questions.rs::consent_requires_a_choice_and_an_explicit_submit,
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
test:tests/questions.rs::a_permission_request_keeps_the_open_form,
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
test:tests.rs::tab_to_answers_enables_shortcuts_and_escape_returns_to_chat,
test:tests.rs::permission_shortcuts_type_in_an_empty_editor,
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
test:tests.rs::chat_enter_never_answers_even_after_the_pause,
test:tests.rs::a_completed_attachment_clears_the_answer_choice, test:tests.rs::an_emptied_editor_pauses_the_answers,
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

While Replace holds the live editor read-only (R-DEXZZ), refuse drops, Paste via file upload and ordinary file and image
pastes visibly before upload. Clear the Replace refusal on unlock. Keep the draft's chips visible, including ordinary
files admitted earlier that finish meanwhile. Dictated recordings stay local for a new Send (R-27FD6).

While locked, each chip stays one control with `.busy(true)` and `.discards(false)` and without the ×. Its accessible
name and hover help give the whole escaped filename and explain that Replace prevents removal (R-R6TZG, R-4J7VJ,
R-XY93X). Keep the Tab stops so the list can still scroll by keyboard past three rows (R-W4PPP, R-A06TZ).

When removal is possible, only the chip's × removes it. Clicking the name does nothing. Hovering it shows the whole
escaped filename even if the chip shows only the start. Pasted images and text share the numbering in R-E2PP7.

Beyond R-PGWZB, a chat's ordinary file uploads go on when the user leaves it (R-6YTCT). One that finishes while no view
of the chat is open adds its chip to the draft that owns its slot (R-F8PMQ), even if that draft is now in history, after
the chips already there, so that each recording stays with its own chip (R-04EA0). Each ordinary upload that finishes
makes exactly one chip, even if a new view opens at the same time, except when a change of agent leaves only a path to
copy (R-6YTCT).

An ordinary paste in the editor offers files and images before the editor takes text. A drop and Paste via file upload
use the same admission rule, including text offered as a file. An agent still starting can take files. Once the agent
ends, fails to start or loses its session, refuse new offers before upload by saying nothing was attached and why the
agent is closed. Keep the closed line itself. The draft's chips stay drawn beside it, removable: those the draft held
when the surface closed, and those of uploads for that draft admitted before it closed that finish after, which would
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

Submission never waits for uploads. Each completed ordinary upload gives the draft a chip, removable unless Replace
holds the live editor read-only. Submission takes the remaining chips' raw host paths as attachments and clears the
chips, leaving outstanding uploads for the next draft. Completing an ordinary upload while browsing history appends its
chip once to the draft that reserved it. If the draft moves to history first, keep its place even for an upload alone
until it finishes. Submitting that draft itself leaves its pending uploads for its successor. During a walk check
dictation's slot on the set-aside draft (R-04EA0, R-27FD6). If a voice upload's owning draft is in prompt history when
the upload finishes (not brought back to the active draft before completion), it makes no chip in history and stays on
the saved-recording bar for a new Send (R-27FD6, R-3J7J9). Removing a chip drops its path from the prompt and leaves the
uploaded file alone. Refuse a kept draft with more than 32 chips by count, leaving it intact. A handed-back prompt's
attachments (taken back, refused or cut off) come back as chips only into an editable prompt box with no text, chips or
uploads under way and no history walk under way (the editor then shows an entry, not the draft the walk set aside,
R-F8PMQ); otherwise keep them with the prompt in history and give a reminder only for files that cannot be restored
(R-DBDAA, R-A70GF). An attachment count refusal never says the prompt is too long.

The terminal set alone routes carried upload notices once a remembered tab's restore settles (R-6YTCT, R-P79B4). Only
when no shell tab is chosen does it hand them to the direct-agent surface.

enforced_by: test:tests/undelivered.rs::a_late_recording_stays_on_the_bar,
test:tests/undelivered.rs::recalled_recordings_follow_an_edit_or_a_submission,
test:tests.rs::a_dropped_file_rides_the_next_prompt_as_a_removable_chip,
test:tests.rs::only_the_remove_button_discards_an_attachment,
test:tests.rs::replace_keeps_attachment_chips_reachable_but_unavailable,
test:tests.rs::replace_refuses_new_attachments_and_keeps_admitted_uploads,
test:tests.rs::a_background_upload_joins_the_kept_draft_once,
test:tests.rs::an_upload_before_the_first_draw_keeps_the_recordings_chip,
test:tests.rs::a_parked_chat_takes_one_chip_and_reports_failures_in_notices,
test:tests.rs::overlapping_chat_views_share_files_but_not_recordings,
test:tests/questions.rs::a_returning_chat_counts_an_upload_before_opening_a_form,
test:tests.rs::a_file_past_the_bound_is_refused_by_the_count,
test:tests.rs::a_file_dropped_on_a_closed_surface_is_refused,
test:tests.rs::a_drop_must_fit_beside_chips_and_outstanding_uploads,
test:tests.rs::a_starting_agent_can_reuse_a_failed_uploads_slot,
test:tests.rs::a_queued_directory_holds_its_slot_until_it_fails,
test:tests.rs::paste_shares_the_attachment_limit_and_removing_a_chip_frees_a_slot,
test:tests.rs::submitting_leaves_outstanding_uploads_for_the_next_draft,
test:tests.rs::a_refused_drop_and_an_unsent_prompt_stay_visible_as_the_last_upload_finishes,
test:tests.rs::a_closed_surface_shows_both_the_recovered_prompt_and_the_file_refusal,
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

On a listed change of agent, drop the old transcript's history of delivered prompts, answers filled into forms and
interrupted actions with their note. Between chats keep the draft and its chips, displaced local drafts and the
undelivered and unconfirmed messages (R-5NGMH). When a terminal takes over from a chat, drop all that chat's local state
too. A failed start that leaves the old agent listed or restores its record keeps the draft and recovery copies.

Keep the source of a recalled agent prompt through edits and remounts. Clearing the text starts fresh human input, even
with files attached. Undoing that deletion restores the previous source. Removing the last file from a file-only draft
also starts a fresh draft.

The actions a reconnect cut off, and the note about them (R-A70GF), are kept in the same store as the draft, so a view
made again shows the note without parking the terminal set (R-CZFGC). They end with the UI session or a change of agent.

Keep the draft, its meaning (R-51AQN), chips and recordings (R-04EA0) in `drafts::PromptDrafts` for this session in the
current UI session. Write every edit, every pick or dismissal and every change the surface makes itself (`set_text`
reports none). Seed a new editor from that copy, including after Restart. Put the caret at the end as for a recalled
message (R-ATSYP), scrolling its row into view. A closed view or a recovery card can offer the same text for copying
without keeping an editor alive. A reset makes a new UI session, which finds nothing (R-PFA82). A history walk shows
entries without touching the kept draft, and skips only entries without either nonblank text or restorable chips.
Stepping back out of the walk (Down past the newest entry, either arrow when the history emptied under the walk, or
Replace locking the editor, R-DEXZZ) restores the set-aside draft with its meaning, chips, recordings and original
selections, including their direction and which was active, without adding it to history. Moving the caret or selecting
text alone changes how the next arrow acts (R-ATSYP) but leaves the draft set aside. Leaving a walk any other way
(sending, running a built-in, clearing a non-empty entry with Ctrl+C or editing the entry, even pasting the same text)
appends a non-empty set-aside draft to history. Keep its meaning, chips and recordings, even for chips alone. An
ordinary file accepted on the shown choice or a chip removed from it edits that choice. Completion of an upload for the
set-aside draft leaves the walk alone. `drafts::PromptDrafts` keeps that history, including drafts cleared with Ctrl+C
and prompts handed back, alongside the outbox (R-A70GF) for the UI session. On Ctrl+C over a non-empty shown entry, the
shown entry is appended first and the set-aside draft after it, so Up recalls the set-aside draft before that entry.
Prompts the host holds or that are still on their way come first under Up because the history lists them after kept
drafts.

While Replace holds the editor read-only, disable history walking so the user can see and copy the unsent draft.

In the conversation's part of the history, put each undelivered prompt after the prompt that was last when it was
settled, keeping list order for ties. If there was none, or its row is gone, put it first. When the last prompt had no
ID, use the last row of that kind still present. Use a surviving row with the undelivered prompt's own ID in place of
the list entry so Up reaches the text once. After merging, Up shows adjacent entries with the same text, meaning,
ordered attachments and recordings once. For picks, compare the command or choice by identity and whether Tab wrote it
(R-51AQN). Keep the newest entry, including its label and whether Enter should reopen the menu. A replay without IDs can
show the same prompt twice (R-A70GF). Where only the list has the ID, use its text and paths, supplementing omissions
from the matching outbox entry while listed. Never treat absent text as known empty text. The host's list survives
trimming the transcript. Add live entries in order and drop the oldest to the host's limits of 128 entries and 1 MiB
encoded (R-ACCKR).

What the user entered in a waiting form (R-YC4WY) is kept in the same place and for as long, with whether the form was
open and what became of the last answer to it. It holds the whole form it belongs to and comes back only for a form that
asks exactly the same, since a request ID can come back for another question (R-FW5K0). It goes as soon as the form is
settled, by anyone. The prompt draft is untouched by a form that takes the editor's place, a history walk included.

Check the whole UI session before quitting (R-WP6AH). A draft can outlive its editor, a minimized form can still hold
answers and a current recovery offer can point outside the editor even though history alone never counts.

Offer the oldest blocking question first, then the oldest optional one. Only a blocking question may open by itself. If
it displaces an optional one, retain both drafts and bring the optional one back minimized. A submission in flight keeps
its place until settled so a refusal still reaches the right draft.

enforced_by: test:tests/draft_kind.rs::an_ended_draft_scrolls_and_copies_the_original_text,
test:tests.rs::typing_after_remount_appends_to_the_restored_draft,
test:tests.rs::remount_reveals_the_end_of_a_long_draft,
test:tests.rs::a_restored_draft_and_a_history_walk_do_not_open_the_menu,
test:tests.rs::replace_restores_the_draft_set_aside_for_history,
test:tests.rs::ime_upload_cancel_keeps_returned_clear_literal, test:tests.rs::ime_upload_commit_edits_the_returned_word,
test:tests.rs::ime_upload_remount_drops_the_changed_command_pick,
test:tests.rs::ime_upload_interrupt_keeps_the_visible_suffix,
test:tests/questions.rs::a_reopened_session_keeps_the_answers_of_the_same_form_only,
test:tests/action_notes.rs::a_switch_preserves_only_interrupted_actions,
test:tests/action_notes.rs::a_delivered_message_outlives_the_run,
test:tests/action_notes.rs::a_second_drop_during_catch_up_survives_switching,
test:tests/questions.rs::a_permission_request_keeps_the_composing_field,
test:tests/questions.rs::what_became_of_an_answer_outlives_the_view,
test:tests/questions.rs::a_form_goes_with_its_agent,
test:tests/undelivered.rs::up_recalls_undelivered_prompts_in_place_until_clear,
test:tests/undelivered.rs::a_live_list_uses_local_text_only_while_its_id_survives,
test:transcript.rs::the_129th_undelivered_prompt_evicts_only_the_oldest,
test:transcript.rs::recall_eviction_counts_encoded_bytes,
test:tests.rs::up_and_down_walk_the_prompt_history_back_to_the_draft,
test:tests.rs::recalled_agent_prompt_keeps_its_source_across_a_remount,
test:tests.rs::undo_restores_the_recalled_agent_prompt_source,
test:tests.rs::consecutive_history_steps_restore_the_drafts_directional_selections,
test:tests/draft_kind.rs::adjacent_fragments_keep_the_latest_dismissal,
test:tests/draft_kind.rs::up_collapses_reworded_picks_but_distinguishes_completions,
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
test:tests.rs::a_set_aside_draft_keeps_its_arrow_pick_in_the_history,
test:tests.rs::stepping_back_out_of_a_walk_adds_nothing_to_the_history,
test:tests.rs::a_refused_send_keeps_the_walk_and_its_draft,
test:tests.rs::a_refused_built_in_keeps_the_walk_and_its_draft,
test:tests.rs::up_recalls_file_only_messages_from_each_source,
test:tests.rs::arrows_choose_the_answer_after_a_message_that_had_only_files

### R-2TX7X: A form's answers are judged apart from its drawing

`question.rs` holds a waiting form with everything entered in it, and says what may go out. It never sends. The view
asks the guard (R-K1HWE) first, then the model.

The request gives fields in an order and says nothing about how two of them relate, so neither does the model (R-K9N6P).
A choice can share its screen with a separate text field only when the form has just those two, in either order, the
text is optional and has no format, and the choice has no write-in. Their names never matter. When both hold an answer,
both go out, and the screen says so, since the text could be taken for a replacement of the choice.

When a choice allows a write-in, there is just one answer. Typing clears the selection. Picking a row clears the text,
including the editor's copy. Consequential requests have no defaults and require an answer to every field.

A field without an answer is left out of what is sent. That is different from an empty text, an empty selection, `false`
and zero, which are answers. So a yes-or-no field starts with neither chosen unless the request proposes one, and the
review shows `Skipped`. A user who empties a text field or toggles every option off gave no answer. The one exception is
a field whose own default is empty: that default stands until the user skips or clears the field. Declared defaults are
filled in, in plain sight, and go out only with the user's Submit.

`farhelm_proto`'s shared check judges every value, here for the user's sake and again at the supervisor (R-77XBE). The
model trims surrounding whitespace from numbers and from text with a format (`Date`, `DateTime`, `Email`, `Uri`), so
validation, review and what is sent agree. Whitespace alone there means no answer. Keep the draft, plain text answers
and write-ins as typed. The only field check the model adds is whether what was typed is a number at all.

What is wrong with a field shows once the user tries to go on from it, except a text that has grown too long, which
shows at once. The review opens only when every field is right, and otherwise the form goes to the first one that isn't.
A step opened from the review goes back to it.

`Form::is_for` compares the whole request but the time it was asked, since a request ID can come back for another
question and a reconnect can lose the time (R-FW5K0, R-6A50T).

enforced_by: test:question.rs::only_a_choice_with_an_optional_text_shares_a_screen,
test:tests/questions.rs::a_write_in_replaces_one_option_and_survives_a_blocking_question,
test:question.rs::a_choice_and_the_text_beside_it_go_alone_or_together,
test:question.rs::no_answer_is_told_apart_from_an_empty_one,
test:question.rs::formatted_answers_trim_only_for_validation_review_and_submission,
test:question.rs::whitespace_alone_skips_only_a_formatted_text_field,
test:tests/questions.rs::review_and_submit_use_the_trimmed_email,
test:question.rs::a_long_form_goes_step_by_step_to_a_review,
test:question.rs::the_review_waits_for_every_step_to_be_right,
test:question.rs::a_text_that_grew_too_long_says_so_at_once_and_the_rest_waits,
test:question.rs::answers_too_large_to_send_together_are_refused_before_they_go,
test:question.rs::the_highlight_starts_on_the_proposal_and_wraps, test:question.rs::a_form_is_recognized_by_all_it_asks,
review

### R-04EA0: Tracking an inserted instruction

Track the instruction by comparing the text before and after each change (common start and end), including changes the
surface makes itself (R-F8PMQ). Where that is ambiguous at the instruction's edge, drop the range so the text shows in
full. An edit that leaves the instruction's bytes in place counts as outside it. Putting a prompt back can escape its
first word (R-3K9DF). Move the range by the same amount.

A recording belongs to its chip. Removing the chip drops the recording and leaves the text. A dropped range leaves the
recording with its length and path.

The shown entry and the set-aside draft each keep their own chips, recordings and ranges (R-F8PMQ). During a walk,
reserve a new recording's slot on the set-aside draft. Insert the instruction with the recording only while that slot
belongs to the active draft (shown or set aside); if the owning draft is in prompt history when the upload finishes,
insert nothing into history and keep the recording on its bar (R-27FD6, R-3J7J9, R-1S9PD).

enforced_by: test:tests/undelivered.rs::a_late_recording_preserves_a_command_fill,
test:tests/undelivered.rs::recalled_recordings_follow_an_edit_or_a_submission,
test:tests.rs::recording_ranges_follow_edits_and_chip_removal,
test:tests.rs::a_recording_follows_text_accepted_by_unmarking,
test:tests.rs::an_upload_keeps_recording_ranges_current_during_composition,
test:tests.rs::recalled_text_never_borrows_the_drafts_recording_range,
test:tests.rs::retracted_recording_follows_the_escaped_command_name,
test:tests.rs::voice_preserves_the_draft_set_aside_during_a_walk, test:view.rs::ambiguous_edges_lose_the_instruction

### R-NZ6AQ: A copy is the drawn text

Anchor and moving end each identify a cached row, a text within the row and a character boundary in its escaped shown
text. Keep direction until ordering the endpoints for drawing and copy. Use the same half-open span for the live
highlight, release and later Copy (R-85GG7). Map the painted layout back to `HostSentence::shown_text`, accounting for
wrapping, alignment, clipping and pan. Keep grapheme clusters and visible escapes whole, preserve reading order and omit
drawing-only isolates and column breaks. Tint only the selected fragments without changing shaping or wrapping. Build
the clipboard string only on copy.

Select displayed text in a folded row by character. Omit the clipped tail and the pane's cut mark. Keep shortened paths
as shown. Work-group headings select and copy as one full summary. Never include hidden bodies. An open row copies just
the selected text. Select an inner exploration heading by character. Only the outer summary is one unit, even when
narrowed. Select and copy the displayed text without separate status or time labels, including on settled forms.
Work-group counts remain part of the summary. Omit separate line and edit counts, status, approval waits, tool and turn
times, reply and form ages, the gutter, added bullets, disclosure marks, rules and hover-only text. Keep times in the
text itself, including a recording's duration, `Turn complete · 4s` or `Worked for 48s`.

Copy the selected portions of the first and last cells and all explicit cells between them in reading order, including
those outside the viewport. Inside one cell copy only the selected text. Use `shown_text` for each explicit cell. Keep
tabs between cells and newlines between rows, including explicit empty cells. Omit padding, wraps and separators for
untouched neighbours. Clamp missing cells to the end of the last explicit cell. Treat a surplus line as literal prose.
Count a pinned heading once (R-PW8TS, R-Z6HX9).

Drop the selection on a replacement snapshot, opening or closing a fold, revealing an address, going inert (R-NFHM0) or
edits through the last selected row, except a new work-group summary above it and the following case (R-9AFFA). An
append to the last selected row preserves the span if item identity, displayed text through the end, cell boundaries and
both character boundaries remain intact. Replacement or withdrawal still invalidates it even when spelled identically.
Reflow, clock updates and appends below leave the selection intact unless a folded row's cut moves into selected text.
Refresh and recheck before every write, including a release from an older frame. Only one handler may finish a gesture.
Write a completed nonempty selection once with `components::write_clipboard`, which counts the write (R-1JGRX).

Copy table writes the complete retained table including headings without metadata through the same tracked writer, and
each click that copies the table confirms locally on its button as `✓ Copied` for 1.5 seconds. The button keeps its
width. A click on a table that is gone, or on an inert or hidden surface, writes nothing and says nothing.

On Linux Ctrl+Shift+C copies the transcript selection. Ctrl+C keeps its editor and stop behavior (R-DBDAA). On a Mac,
the Edit menu's Copy and Cmd+C copy the transcript selection from anywhere in the surface (R-C65ZF, R-KJ5VF). Either
copies the editor's own text selection instead while the editor is drawn, holds focus and has text selected. A selection
Kit kept in an editor that lost focus or is not drawn never takes precedence.

The row of a settled form (R-YC4WY) copies its selected text, folded or open, without separate status or time labels. A
waiting form isn't in the transcript. While its text field has focus, copying means that field's selection, as the
editor's. A waiting permission request is outside the transcript too. Its Copy button writes the raw text through the
same tracked writer, an exception to copying what is drawn (R-N40W8).

enforced_by: test:tests.rs::a_table_at_the_start_of_a_reply_copies_without_its_age,
test:tests.rs::drag_copies_only_the_highlighted_characters,
test:tests/tables.rs::copy_table_confirms_only_the_table_copied,
test:tests/tables.rs::rows_without_links_work_until_they_are_hidden,
test:tests.rs::permission_copy_preserves_raw_diff_and_patch_text,
test:tests.rs::permission_copy_warns_for_hidden_request_text,
test:tests/questions.rs::an_opened_row_shows_all_that_was_asked_and_sent,
test:tests.rs::a_drag_across_rows_copies_what_they_show,
test:tests/work.rs::a_narrow_heading_keeps_its_failures_and_copies_everything,
test:tests/work.rs::a_selection_in_open_work_outlasts_the_calls_that_reword_its_heading,
test:tests.rs::a_cut_drawer_copies_only_visible_text_and_offers_no_links,
test:tests.rs::a_clock_tick_preserves_the_selection_without_copying_times,
test:tests.rs::a_selection_goes_when_the_rows_above_it_change,
test:tests.rs::the_edit_menus_copy_copies_selected_rows_from_the_transcripts_stop,
test:tests.rs::a_selection_left_in_a_hidden_editor_does_not_block_copying_the_rows,
test:tests.rs::a_selection_left_in_an_unfocused_editor_does_not_block_copying_the_rows,
test:tests/tables.rs::a_replacement_retires_link_presses_and_copy_ranges,
test:tests/tables.rs::copy_table_copies_what_every_cell_shows, test:tests/tables.rs::a_selection_copies_partial_cells,
test:tests/reach.rs::leaving_out_rows_shows_in_nothing

### R-NFHM0: How a row's links are found and followed

Retire outgoing link hits, pending checks and presses on text replacement or withdrawal before the next frame can draw
the new targets. Check shortened patch lines as excerpts as for shortened diffs.

Beyond R-Z6HX9, recognize complete addresses and paths in the row's displayed host text across style boundaries
(`farhelm_grid_model::text_links`). A fragment recognized only when a styled span is read in isolation is ambiguous and
gets no separate link. For example, `**https://one.example**:bad/docs` offers no link to `https://one.example`. Keep
only matches that neither contain nor touch an escape in the whole row (`HostText::plain_stretches`). A printed address
that `web_target`'s strict rule refuses is no link. In the first changed line of each side of a diff marked `truncated`,
or of any diff in a call that ends with `CUT_DIFF_TEXT` (R-BGGMT), offer no address or path that may continue past a cut
marker (`farhelm_grid_model::text_links_in_excerpt`): the fragment could name another file or address. One that is whole
between the markers still links. While a folded row is cut at the pane's edge, or its stat is cut or partly left out
(R-F20D9), none of its links gets a hover, check or click. Judge that from the painted layout. The ask bar's copy of a
request's own details offers none. The file name in a recording's header, open or closed, offers no link (R-MQKCY). It
could resolve to another file in the session's directory. The full path inside is never shortened and links only as a
whole, like an attachment row's.

Within tables recognize across styles only inside one cell, applying length limits to the original line. Never link an
altered target or fragment. Use clipped painted probes and require the whole target in view. Discard stale hits, checks
and presses on pan or reflow. Apply the toggle hold to links moved under the pointer by table layout or pan, keeping
ordinary vertical scroll hover refresh.

For a differing Markdown label to qualify, check the original target before normalization. Require one printed web match
spanning all of it and `web_target(raw, true)`. Count each hidden target once toward the row's 8192 UTF-16 units
(R-1A6GH). The label must fit without shortening. Neither label nor target may contain or touch an escape. Reject
competing URL or path matches across a label boundary. Never join spans into a destination, extract a smaller link from
a refused target or offer another action within the label. A label identical to its target follows the printed rules.

A shortened path and any other differing label are controls that reveal the line. No link may contain or touch either
one. Never check or link a shortened path, even if its visible tail looks like a path on its own. A target spelled out
in an opened line is a link only if the recognizer accepts all of it, apart from a `:line` suffix on a Markdown path. An
attachment links only as one recognized path, with no suffix exception. Revealing an address, opening or closing a line,
any drawer or its `… N more lines` or `… N earlier lines` (with or without a `shortened` or `partial` label), or a group
of either level, and a table's layout or pan, hold back whatever link lands under the pointer until the pointer moves.
It gets no hover or check, and a click there does nothing, without a refusal. Neither a rebuild that draws the same link
there nor a key press ends this hold. A different link that scrolling or new output brings there later responds as
usual. This keeps the second click of a double-click from following a link the first click just moved into place.
Otherwise, in an opened line, a click on a live link belongs to the link. A click on a table's cut-off address,
qualifying web label or path does nothing. A click elsewhere, including a cut-off toggle label, closes the line.

Keep a web reveal in the view, separate from the source-text folds (R-W4Y0S). Identify the full session, reply item,
logical line or table row and cell, and source span. Check the spelling and original target on refresh. Drop the reveal
on replacement, withdrawal, eviction or reset. Update the sentence, measurements, table layout, selection and hits
together, keeping the scroll anchor (R-Q76YA). Measure, hit-test and copy the visible spelling. Keep the full target in
the accessible name exactly once, including when visible.

The pointer is mapped to a link by the row's drawn text itself (`TextProbe`: the GPUI text layout of the last painted
frame), never by measuring the monospace face, so wrapping and emphasis cannot shift a link from where it is drawn. A
probe answers nothing until its row has been painted. Only linked text gets a link probe. Selection may use the same
painted layout for all visible selectable text. Drop it when no longer painted. Keep links only for rows with one, by
row index (`TranscriptLinks`), so looking for the link under the pointer never goes through a long transcript without
links. A hover, a press and a refusal's hold are on the row by index and by identity (`RowIdentity`), the link's number
in the row and what it does; a redraw in which that row does not hold that link at that number ends them. So does one
that leaves the row out (R-9AFFA), which then has no probe and no link. A row that comes into reach asks about no file
by that alone. Only a pointer on its link does. The display, and an Escape that puts it away, belong to that hovered
copy, so another copy of the same address gets its own display. Scrolling, following new output and rows rebuilt in
place move text under a pointer that has not moved, so after every paint, while the pointer rests over the transcript
with no press or selection drag under way, the hover is looked up again where the pointer is: a link that moved away
loses its hover and its display, and one that moved under the pointer gains them unless revealing an address, opening or
closing a line, a drawer or a group, or a table's layout or pan, put it there (R-Q76YA's scrolling is untouched). A
change of the gap above a short transcript (R-Q76YA) moves its rows too: new output, a fold, a resize. It drops a link
press under way and keeps the release from opening or closing a line, a drawer or a group, since what the user pressed
is elsewhere now, and a hover ends if its link left the pointer. It doesn't arm the hold: a link that new output brings
under a resting pointer this way gets its usual hover. A fraction of a pixel, as a fractional display scale can produce
with nothing changed, is no move. The same link found again keeps its hover, its check and any hold, except that all
three go when the table under the pointer is panned, also by a wider pane that pulls its view back, or its columns or
indentation change, or when the rows move because a pinned heading comes, goes or changes its height.

A primary link click needs one press and its matching release on the same link. The press can start text selection.
Later clicks only select on unchanged text if earlier clicks in the series took no action. Crossing the drag threshold
rules out a click through release, even if the selection empties or becomes invalid (R-85GG7). Another press or a
release of a different button anywhere in the window cancels both the pending click and the unfinished selection. So
does the set choosing a shell tab, or the session pane parking the direct surface, with or without its shell tabs, for
another session (R-CZFGC), which also withdraws the row probes and marks the transcript as not drawn until the next
draw, so a press dispatched to the old frame starts nothing: no link, no selection, no fold, no opened line, no drag of
a table's scrollbar and no Copy table, whether or not the row pressed has a link. The window losing focus cancels both
as well, since the release can then go to another window. A completed selection survives either while its text stays the
same under R-NZ6AQ's append and invalidation rules. A drag past the selection threshold, movement past the click jitter
anywhere in the window or going inert cancels the click. Going inert also ends the selection and the link's hover, which
closes its display and withdraws its check; while inert, a press or move that reaches the rows of the frame drawn before
the veil starts no click, selection or hover, and a repaint looks no hover up.

On hover over a qualifying web label, judge the displayed label with the grid model's bounded warning checks (R-QFVNG,
R-B0RDQ). Only a warning quote may be shortened (R-MFT3Y). Capture the first primary press before layer dismissal.
Opening needs the last fully presented, uncovered disclosure for this occurrence (R-99F5K). A scheduled paint doesn't
count. Recheck the session, occurrence, displayed claim, raw URL, painted geometry, route and disclosure generation at
release. A press can dismiss its own display. Cover, replacement or a stale hit cannot authorize opening.

A valid press before presentation, including while Mac locality is pending, reveals on matching release even if the
panel or locality arrives meanwhile. A panel that cannot fit also permits a deliberate reveal. Neither case permits
opening. Respect Escape, cover, refusal holds and a failed locality read. A cancelled click reveals nothing. Consume the
gesture once so the row cannot toggle on the same click. Ignore Mac activation clicks and later clicks of a series on a
qualifying web label. File clicks remain independent (R-M5XPE).

A drag that is selecting text opens no display for the links it crosses and closes one that opened after its press. The
display would take the drag's moves, and the selection would stop short. The link it ends on gets its display after the
release, beside the pointer.

Right press on a qualifying web label replaces the hover with a focus-taking `Popover::menu` at the pointer (R-MRDFC).
Bind it to the same occurrence as a reveal. Keep it in place when the link moves and stays valid. On loss of the anchor
or live hit, including withdrawal, use `guards_auto_close` and `close_auto` (R-7W585). Preserve the selection, draft and
scrolling. Use ordinary dismissal for Escape, an outside press (consume it), a command or reset. Restore focus under
R-DK175. Close the menu and take a fresh return mark before asking for tunnel consent.

Measure and check presentation of the whole menu, including commands and help. Use the same escaped, isolated disclosure
as on hover, never a shortened header. If the full disclosure cannot fit, keep the complete URL available to assistive
technology and require the warning and Copy link to fit together. If even those cannot fit, offer nothing. Check for
cover over the required information and command (R-PKRA3). Hide a command's help in any frame where it would cover the
menu, since that would refuse every command. Each command already shows the same words. Leave the menu's outer 2 pixels
out of the check, because the help's notch touches the border. Copy link writes the serialized browser URL once through
the tracked writer (R-KB6F9, R-1JGRX).

The opening release chooses nothing. Require a separate press on a shown command with the disclosure unchanged through
release. Use the shared menu highlight (R-9GM3R). Apply early arrows and Enter in order (R-G9FHQ). Bind at most one
pending activation to the available choice at Enter and run it once when the first valid frame is shown (R-TS3VJ). Never
wait for locality to add a command. Neither a held Enter nor a key meant for the menu may submit the draft or answer a
question. Cancel pending activation on dismissal, replacement or invalidation. Before any action recheck the session,
occurrence and presentation. A changed route or hint invalidates the earlier disclosure. A stale choice neither writes
the clipboard nor contacts the host.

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
tunnel request both use the original UTF-8 bytes of the printed address or Markdown destination, never its parsed
serialization, so encoding cannot move a link across the limit. Other admitted primary clicks open the parsed
serialization (R-MFT3Y) through the app's browser opener. Other printed web addresses have no display. The tunnel notice
sits under the links' message line in the transcript's top overlay, hidden while the surface is inert.

enforced_by: test:tests/work.rs::opening_earlier_lines_holds_back_the_link_under_the_pointer,
test:tests.rs::a_printed_web_address_opens_on_click, test:tests/web_menu.rs::early_enter_opens_once,
test:tests.rs::a_selection_drag_across_a_web_label_opens_no_display,
test:tests.rs::a_selection_drag_along_a_web_label_shows_its_address_afterwards,
test:tests/web_menu.rs::command_help_never_covers_the_menu, test:tests/web_menu.rs::warned_copy_supersedes_file_copy,
test:tests/web_menu.rs::lost_menu_protects_draft, test:tests/web_menu.rs::menu_stays_at_opening_point,
test:tests.rs::web_label_pending_locality_reveals_only_the_pressed_occurrence,
test:tests.rs::web_label_changed_route_cancels_the_click,
test:view.rs::only_a_whole_plain_address_acts_through_its_label, test:view.rs::a_web_reveal_belongs_to_one_span,
test:view.rs::hidden_destinations_count_once_toward_the_line_limit,
test:tests/tables.rs::a_replacement_retires_link_presses_and_copy_ranges,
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
test:tests.rs::a_cut_drawer_copies_only_visible_text_and_offers_no_links,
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
test:tests.rs::a_link_inside_escaped_text_stays_escaped_and_plain, test:tests.rs::an_excerpt_does_not_link_fragments,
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
