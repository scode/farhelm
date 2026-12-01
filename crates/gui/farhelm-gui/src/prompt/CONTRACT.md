+++
summary = "The prompt: the one way to ask a question; answers act on the frozen value the question showed; centered, anchored and inline presentations; fallible answers."
depends = ["crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/layers"]
implements = ["destructive-consent","keyboard-focus","desktop-chrome-and-ui","helm-connection"]

[[owns]]
path = "crates/gui/farhelm-gui/src/prompt_tests.rs"
tag = "move"
reason = "the prompt's tests; belong in prompt/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/prompt.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the prompt's consumer contract is about 38 atomic rules (freezing, presentations, rewording, fallible answers); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "many one-line consumer rules whose details are short; the summary runs a few points over 18%"
+++

# Questions: the prompt

What feature code may rely on and must do when it asks the user a question. The prompt
(`crates/gui/farhelm-gui/src/prompt.rs`) is the strongest contract in the GUI: a confirmation acts on what it showed,
never on what is current when the answer arrives.

## Summary

**Asking, and acting on what was shown**

- R-2JEE1: The prompt is the one way to ask the user a question.
- R-CYFE7: A confirmation freezes its targets, consequences and preconditions when it opens; its answers act on that
  frozen state (exceptions in detail).
- R-6DWQA: The launcher's YOLO and hook setup questions keep their source warnings live until answered.
- R-2GRVD: Plain Replace's guarded answer can carry over a concurrent rename.
- R-K0WA9: Commands name targets by stable id, never by list position; the helm refuses a target that is gone.
- R-2ZREY: Each route's existing refusal of a target changed since its prompt stays.
- R-DRQ71: No new generic precondition protocol on the helm or supervisor.
- R-DT3YT: A control that asks a question or sends a request acts on what was shown: its handlers carry the drawn
  session key, row, skip preference and command-determining state.
- R-TS3VJ: `prompt::when_shown` admits an action snapshot only once its frame is shown, not merely drawn; a handler for
  a drawn but not yet shown frame may have to refuse the press; whether this lets the tab close chord refuse an enabled
  close button (R-M0DN7) is undecided (open question).
- R-2TZ5M: Live state may refuse a missing or unavailable target; question and request use the snapshot that admitted
  the press; whether this lets the tab close chord refuse an enabled close button (R-M0DN7) is undecided (open
  question).

**Answers**

- R-QBE86: Cancel and the confirming answer sit at the ends, extra answers between them in the order added.
- R-0G28N: Extra answers act on the shown value, the first answer pressed wins, and focus never starts on one.
- R-70PPJ: Cancel may be relabelled or given its own hover help without changing what it does.

**Bodies and presentations**

- R-4S1GB: A centered question's body is a view built once from the frozen value.
- R-JJ9F1: A body control is not an answer and sits in Tab order between the text and the answers.
- R-RAYAX: A body's host values are drawn by the feature through the host-text element.
- R-N8YZF: What a body view reads beyond the frozen value is the feature's to keep frozen.
- R-4V48E: Only centered questions take a body, header tile, footer note and width.
- R-DQ0GN: An option set on a question asked a way that ignores it fails a debug build.
- R-0WP18: A question is centered over a veil, anchored beside its control, or inline in its owner, with the same rules.
- R-4F46F: An inline question is not a layer; it takes focus unless the user moved on, and returns it inside its owner.
- R-KB8RG: Escape on an inline question is Cancel and does not reach the owner's dialog.
- R-66F7N: An anchored question's text stops at about twelve lines; a host-value line scrolls instead.
- R-GQ2XD: An anchored question closes on a press outside it, which nothing vetoes, and when its subject is gone;
  whether losing only its anchor closes it is undecided (open question).

**Rewording in place**

- R-BW9DK: A centered question can be reworded in place while open (the bulk Stop and Delete question).
- R-DAVT7: A reword replaces the words and the frozen value together; layer, answers and focus stay.
- R-MND9D: A reword does nothing once the question closed or while an attempt is in flight.
- R-45WFZ: A non-Cancel answer after a reword does nothing until a frame showing the new words is on screen.
- R-0Q647: The bulk question returns focus to the marked bar's menu (not the button) when the bar's Stop or Delete asked
  it, or to the pre-menu focus when the marked menu asked it.
- R-16YDR: The bulk question gives its text a keyboard scroll stop when its rows can run past the dialog.

**Fallible answers**

- R-GYPW2: An answer that can fail keeps its question open, answers frozen, until it reports.
- R-TRBNN: The host remove confirmation stays up through its request and shows the helm's refusal.
- R-VMEW7: Focus stays on the pressed answer during the attempt; a retry is a fresh press.
- R-HJR7J: After a refusal a centered question moves focus to Cancel, inside the question, unless the user has moved on;
  what counts as moving on here is undecided (open question).
- R-53Q3V: Whether presses on the question itself, and on macOS any click, count as moving on before a refusal is
  undecided (open question).
- R-X70QV: Fallible answers exist only on inline questions and centered ones with the empty-click rule.
- R-JGR7C: An inline question's owner stays open while an attempt is unsettled.
- R-PT006: A centered question still closes when its subject goes, mid-attempt too; whether a connection reset may close
  it while its subject and opener remain is undecided (open question).

## Rules

### R-2JEE1: One way to ask

Every question the GUI asks the user goes through the prompt; there is no other way to ask. GPUI's native prompt
(`Window::prompt`, `AsyncWindowContext::prompt`) is banned in the GUI crates, and the prompt is the only type that
renders a question's answer buttons.

enforced_by: lint:crates/gui/clippy.toml::gpui::Window::prompt, check:scripts/check-gui-lints.py, review

### R-CYFE7: Answers act on what the question showed

Beyond R-G9KB0 (an action uses the target, consent and preconditions of the frame shown): when a confirmation opens, it
freezes what it shows (targets, consequences and preconditions). Its answer buttons come pre-wired to that frozen state,
so feature code never wires an answer by hand, and an answer acts on the value presented with the confirmation it
answers.

Exceptions: R-6DWQA and R-2GRVD.

Why: it is the structural fix for the previous GUI's largest bug class, an action that ran on state the user was not
shown.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_confirmation_acts_only_on_what_it_showed

### R-6DWQA: Live source warnings

The launcher's YOLO and hook setup questions keep their source warnings live until the user answers, an exception to
R-CYFE7. Each answer uses the warning shown at that moment.

enforced_by: review

### R-2GRVD: Replace carries a rename

Plain Replace's guarded answer can carry over a concurrent rename. It keeps the original host incarnation, saved launch
choices and Delete guard.

enforced_by: review

### R-K0WA9: Stable ids

enforced_by: review

### R-2ZREY: Per-route refusals stay

The existing per-route refusals of a target that changed since its prompt stay: a delete or restart that goes beyond
what its confirmation said is refused.

enforced_by: review

### R-DRQ71: No generic precondition protocol

No new generic precondition protocol is added on the helm or supervisor. The GUI sends each route's existing
preconditions, and new precondition checks go only where the product already requires them.

enforced_by: review

### R-DT3YT: Acting on what was shown starts at the control

The same rule (act on what was shown) starts at the control that asks the question or sends the request directly, not at
the question alone. Its handlers carry the drawn session key, row, skip preference and the parts of the environment's
state that determine the command.

enforced_by: review

### R-TS3VJ: Shown, not drawn

The prompt's `when_shown` signal admits an action snapshot after presentation. GPUI can draw a dirty frame before
dispatching a key, so a handler for a newly drawn, not yet shown, frame may have to refuse the press. It is the one
frame callback the prompt holds an exception for, and the focus coordinator uses it for menu highlights too.

open-question: I0129.2 says "a handler for a newly drawn frame may have to refuse the press", for every control that
asks a question or sends a request. P0239.4 (R-M0DN7) says the shell tab close chord "is refused only where the tab's
close button is disabled (an inert strip or a close already in flight)", and also has it close "the shown shell tab".
They give different answers when the close button is enabled but the tab was drawn and not yet shown. May the close
chord refuse an enabled close button in that case? The open queue item
`review_feedback_queue/trailing-close-tab-shortcut-acts-on-unshown-tab.md` depends on the answer. The other side is
R-M0DN7 (see also R-2TZ5M). Old precedence, not a resolution: under I0001.2 (now R-STXSN) the product spec governs
observable behavior, which favours P0239.4's side.

enforced_by: test:crates/gui/farhelm-gui/src/test_support.rs::show_next_frame_lets_a_reworded_question_answer, review

### R-2TZ5M: Live state may still refuse

open-question: I0129.3 says "live state may also refuse a missing or unavailable target", for every control that asks a
question or sends a request. P0239.4 (R-M0DN7) says the shell tab close chord "is refused only where the tab's close
button is disabled (an inert strip or a close already in flight)". They give different answers when the close button is
enabled but the chord's target is missing when the press is handled. May the close chord refuse an enabled close button
in that case? The open queue item `review_feedback_queue/trailing-close-tab-shortcut-acts-on-unshown-tab.md` depends on
the same question for an unshown tab (see R-TS3VJ). The other side is R-M0DN7. Old precedence, not a resolution: under
I0001.2 (now R-STXSN) the product spec governs observable behavior, which favours P0239.4's side.

enforced_by: review

### R-QBE86: Answer order

A question has Cancel and its confirming answer at the ends, and may carry extra answers between them, in the order the
feature adds them, for the questions the product asks with more than two (the template editor's "Keep editing, Discard,
or Save", the host confirmations' permanent answer, the YOLO confirmation's guarded and permanent answers).

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::extra_answers_sit_in_order_between_cancel_and_confirm_and_never_start

### R-0G28N: Extra answers follow the same rules

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::extra_answers_sit_in_order_between_cancel_and_confirm_and_never_start,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_confirmation_acts_only_on_what_it_showed

### R-70PPJ: Cancel's wording

Cancel may be relabelled ("Keep editing") or given its own hover help without changing what it does.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_can_word_its_own_cancel

### R-4S1GB: Bodies are built once

A centered question that needs more than lines of text (the host setup confirmation's numbered plan with its Copy plan
button, the host remove confirmation's explanation) carries a body the feature draws. The body is a view built once, as
the question is asked (or reworded), from the frozen value, rather than drawn afresh each frame from whatever is
current, so what it shows is frozen with the rest of the question; its own controls also keep their state (a focus
handle) across frames that way.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_body_is_built_once_and_its_control_sits_between_text_and_answers

### R-JJ9F1: Body controls are not answers

The prompt still owns the answers. A control in the body is not an answer: it never closes the question and is not among
the answers the first one wins among, and it sits in Tab's order between the question's text and its answers, while
focus still starts where the answer rules put it.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_body_is_built_once_and_its_control_sits_between_text_and_answers

### R-RAYAX: Host values in a body

The prompt cannot see inside the body, so the feature draws host values there through the host-text element as it would
anywhere else.

enforced_by: review

### R-N8YZF: The body's other reads

The prompt builds the body once from the frozen value, but what a feature's body view reads while it draws, beyond that
value, is the feature's to keep frozen.

enforced_by: review

### R-4V48E: Options only centered questions take

A centered question also takes the host dialogs' header tile, footer note and width, passed through to the dialog frame.
Anchored and inline questions take none of the four (body, tile, note, width): no question asked those ways needs them,
the anchored look would restyle a body, and an inline question returns focus itself only from its answers.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_questions_tile_note_and_width_reach_its_dialog_frame

### R-DQ0GN: Ignored options fail loudly

The four centered-only options (body, header tile, footer note, width), the loud look (inline only) and the empty-click
and Escape-home rules (the layers only; an inline question leaves both to its owner's dialog) fail a debug build when
set on a question asked a way that ignores them, so a question moved to another presentation fails a debug run, and its
tests, instead of losing an option unseen.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_centered_question_with_an_option_it_ignores_fails_a_debug_build,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_anchored_question_with_an_option_it_ignores_fails_a_debug_build,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_question_with_an_option_it_ignores_fails_a_debug_build

### R-0WP18: Three presentations, one set of rules

A question is centered over a veil, anchored beside the control it is about, or drawn inline inside the surface that
owns it (the launcher's YOLO question in its body), with the same rules in all three.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_anchored_question_sits_below_its_anchor_and_closes_like_a_menu,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::the_yolo_question_does_not_open_as_a_layer

### R-4F46F: Inline questions

An inline question is not a layer: its owner decides where it is drawn, and the prompt decides how it looks and answers.
It takes focus on its starting answer when it opens, unless the user has moved on, and an answer returns focus to what
held it before, inside the owner's dialog.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_question_answers_once_and_returns_focus_inside_its_dialog,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_question_that_arrives_after_the_user_moved_on_waits

### R-KB8RG: Escape on an inline question

Escape on an inline question is Cancel and does not reach the owner's dialog. An inline question draws plain, or loud as
the YOLO confirmation is.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_questions_link_opens_without_answering_and_escape_on_it_cancels

### R-66F7N: Anchored questions stay in the window

An anchored question's text stops at about twelve lines so its answers stay in the window. Its own words are always
whole, while a line naming a host value (a quoted session title) gives up the height and scrolls, with the wheel and
with Page Up, Page Down, Home and End from the answers, so the keyboard reaches it with no stop of its own.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_anchored_question_quoting_a_huge_title_keeps_its_answers_in_the_window

### R-GQ2XD: How long an anchored question lives

An anchored question closes when the user presses outside it, which nothing can veto, and when its subject is gone.
Whether it also closes when only its anchor goes, while its subject is still there, is undecided.

open-question: I0138.11 says "An anchored question closes on a press outside it or its anchor going, which nothing can
veto"; R-2805S (P0394.1) says a confirmation goes away only "when the user closes it, when whatever opened it closes it,
or when the thing it is about is gone". Today the code closes an anchored question whenever its anchor goes (the layer
manager drops a popover whose anchor element is no longer drawn), so a question asked under the terminal's all-tabs
button closes when that button hides although its tab still exists. Does an anchored question whose anchor goes close,
or move to the middle of the window? The other side is R-2805S. Old precedence, not a resolution: P0376.1 (now R-ZQNZD)
makes the focus rulebook the maintainer confirmed the intended behavior where the UI differs, and under I0001.2 (now
R-STXSN) the product spec governs observable behavior; both favour P0394's side (losing only its anchor does not close
it).

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_anchored_question_sits_below_its_anchor_and_closes_like_a_menu,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_closes_when_its_subject_is_gone

### R-BW9DK: Rewording in place

A centered question can be reworded in place while it is open, for the product's bulk Stop and Delete question, which
rewords itself when an accepted target changes.

Why: closing it and asking the replacement moved focus back to the starting answer on every listing change and could
take focus out of an approval card beside the dialog.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_reword_changes_the_words_in_place_and_keeps_focus_where_it_is

### R-DAVT7: What a reword replaces

A reword replaces the title, the summary and lines, the body and the confirming answer's label and help together with
the frozen value, so what is drawn and what the answers act on still match. The layer, the answers and their focus
handles stay, so focus does not move.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_reword_changes_the_words_in_place_and_keeps_focus_where_it_is

### R-MND9D: When a reword does nothing

A reword does nothing once the question has closed, and nothing while an attempt is in flight, since that attempt was
handed the old value.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_reword_after_the_question_closed_does_nothing,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_reword_waits_out_an_attempt_in_flight

### R-45WFZ: Old answers cannot authorize new words

Beyond R-G7ACS (a changed bulk target rewords the question and nothing dispatches by itself): an answer other than
Cancel that arrives after a reword and before a frame showing the new words is on screen does nothing. Shown, not drawn,
because GPUI draws a dirty window before it handles a key and shows that frame only at the next frame.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_answer_after_a_reword_acts_on_the_new_value_once_it_is_shown

### R-0Q647: Where the bulk question returns focus

The bulk Stop and Delete question returns focus on every close to a control its asker names when the bar's own Stop or
Delete asked it (the marked bar's menu, not the button), and to what held focus before the marked menu opened when that
menu (a right press's or Shift+F10's) asked it, since the menu closes and returns focus there before the question opens.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_can_return_focus_home_or_to_a_named_control,
review

### R-16YDR: The bulk question's scroll stop

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_given_a_scroll_stop_lets_the_keyboard_reach_its_text

### R-GYPW2: Fallible answers

An answer whose action can fail keeps its question open, every answer frozen, until the action reports how it went:
success closes the question as any answer does, and failure shows the reason inside it and arms the answers again (the
product's YOLO question "stays up with the reason" when stopping to ask fails).

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_failing_answer_keeps_its_question_up_with_the_reason,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_failing_confirming_answer_keeps_a_centered_question_up_with_the_reason

### R-TRBNN: Host remove is fallible

The host remove confirmation is a fallible-answer question: it stays up through its request and shows the helm's
refusal.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_failing_confirming_answer_keeps_a_centered_question_up_with_the_reason

### R-VMEW7: Focus during an attempt

Focus stays on the pressed answer while the attempt runs. After a failure an inline question leaves it there, while a
centered one moves it to Cancel (R-HJR7J). A retry is a press on the answer again.

Why: so the refusal can be dismissed with Enter or Escape rather than Enter sending the refused action again.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_fallible_confirmation_can_retry_after_a_refusal

### R-HJR7J: The move to Cancel respects a user who moved on

A centered question's move to Cancel after a refusal does not take focus back from a user who moved on, and the move
stays inside the question. What counts as moving on here is the open question.

open-question: P0379.1 (R-8E0C9) says "Moving on means any key press or any click inside Farhelm"; I0138.4 says "This
departs, narrowly, from [P0379's] 'Who may move focus', which counts any press as moving on: here the user counts as
moved on only when focus is somewhere else when the refusal arrives", and records the departure as the maintainer's
direction; the product rule does not record it. Today the code follows I0138.4: it moves focus to Cancel only while
focus is still on the answer the attempt started from, comparing where focus is when the refusal arrives rather than
taking the press's mark, so a user who tabbed or clicked to another control keeps their place. Which definition holds
here? (R-53Q3V rests on the same question.) The other side is R-8E0C9. Old precedence, not a resolution: P0376.1 (now
R-ZQNZD) makes the focus rulebook the maintainer confirmed the intended behavior and I0001.2 (now R-STXSN) lets the
product spec govern observable behavior, which favours P0379.1's definition, while I0138.4 records a dated maintainer
direction for exactly this case, given after the rulebook's confirmation, which favours I0138.4 and I0138.5.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_refusal_moves_focus_to_cancel_only_while_focus_stayed_on_the_answer

### R-53Q3V: Presses on the question do not count as moving on

A press on the veil or the question's empty space, or an Escape or Close the question held, acts on the question itself
and leaves focus on the answer pressed, which the refusal re-arms; under the macOS click rule a click on another control
during the attempt also leaves focus on the answer pressed. Whether these count as moving on is undecided.

open-question: I0138.5 says these presses "do not count as moving on, and the refusal still moves focus to Cancel",
because leaving focus on the re-armed answer would let Enter send the refused action again; P0379.1 (R-8E0C9) counts any
key press or click inside Farhelm as moving on. Today the code follows I0138.5: the refusal still moves focus to Cancel
after such presses. Do presses on the question itself, and macOS clicks that focus nothing, count as moving on? (The
same question as R-HJR7J's.) The other side is R-8E0C9. Old precedence, not a resolution: P0376.1 (now R-ZQNZD) makes
the focus rulebook the maintainer confirmed the intended behavior and I0001.2 (now R-STXSN) lets the product spec govern
observable behavior, which favours P0379.1's definition, while I0138.4 records a dated maintainer direction for exactly
this case, given after the rulebook's confirmation, which favours I0138.4 and I0138.5.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::under_the_macos_click_rule_a_click_elsewhere_keeps_the_move_to_cancel

### R-X70QV: Where fallible answers may be

Either an extra answer or Confirm can fail on an inline question or a centered one that keeps focus on an empty-space
click. A question with a fallible answer in another presentation (anchored, or centered without the empty-click rule)
refuses to open.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_that_can_fail_opens_as_a_layer_only_centered_with_the_empty_click_rule

### R-JGR7C: Owners stay open during an attempt

An inline question's owner keeps itself open while the attempt is unsettled, through its dismissal hook, as an editor
whose save is in flight stays, so the owner cannot close under the running action.

enforced_by: review

### R-PT006: Some closes cannot wait

A centered question still closes when its subject goes, mid-attempt too. For the host remove confirmation the subject
going is the success. Whether a connection reset also closes it while its subject and opener remain is undecided.

open-question: I0138.12 says "A centered question still closes when its subject goes or the connection resets,
mid-attempt too"; R-2805S (P0394.1) says each confirmation goes away "when the user closes it, when whatever opened it
closes it, or when the thing it is about is gone", and gives no connection-reset reason for closing. Today the code
follows I0138.12: a connection reset closes every layer, so a centered question closes on it even while an attempt is
unsettled, and the attempt's settling then does nothing (the docs of `Question::fallible_alternative` in
`crates/gui/farhelm-gui/src/prompt.rs`). Does a connection reset close a centered question whose subject and opener
remain? (The other side is R-2805S.) Old precedence, not a resolution: P0376.1 (now R-ZQNZD) makes the focus rulebook
the maintainer confirmed the intended behavior where the UI differs, and under I0001.2 (now R-STXSN) the product spec
governs observable behavior; both favour P0394's side (no connection-reset reason for closing).

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_centered_extra_answer_refusal_and_its_subject_going_mid_attempt
