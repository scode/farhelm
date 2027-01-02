+++
summary = "The prompt: the one way to ask a question; answers act on the frozen value the question showed; centered, anchored and inline presentations; fallible answers."
depends = ["crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/store"]
implements = ["destructive-consent","keyboard-focus","desktop-chrome-and-ui","helm-connection"]
implements_rules = ["R-07RYQ","R-2PHC8","R-2743Q","R-M0DN7","R-HGHZ2","R-1QBY8","R-V6G9Y","R-W3WBW","R-G2CDR","R-5BEXS","R-4WW0S"]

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
kind = "summary"
reason = "38 rule summaries come to 4.4 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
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
- R-6DWQA: A change of agent closes the launcher's YOLO and hook setup questions. Otherwise they keep their source
  warnings live and in view until answered (a window too small for that scrolls a changed warning into view), except
  that Replace with pins its captured (or first observed) non-ended direct-agent failed_run across non-ended Error
  refreshes once the inline confirmation opens (R-2PHC8).
- R-2GRVD: Plain Replace's guarded answer can carry over a concurrent rename.
- R-K0WA9: Commands name targets by stable id, never by list position; the helm refuses a target that is gone.
- R-2ZREY: Each route's existing refusal of a target changed since its prompt stays.
- R-DRQ71: No new generic precondition protocol on the helm or supervisor.
- R-DT3YT: A control that asks a question or sends a request acts on what was shown: its handlers carry the drawn
  session key, row, skip preference and command-determining state.
- R-TS3VJ: `prompt::when_shown` admits an action snapshot only once its frame is shown, not merely drawn; a frame that a
  same-request redraw replaces still gets its callback, so what a callback admits must also hold for that redraw
  (detail); a handler for a drawn but not yet shown frame may have to refuse the press, the tab close chord included
  while its close button is enabled (R-M0DN7).
- R-2TZ5M: Live state may refuse a missing or unavailable target, the tab close chord's included while its close button
  is enabled. Question and request use the snapshot that admitted the press, except that the host removal question reads
  the host's connection phase and build as it opens, and the Hosts questions before deleting or suspending a sandbox or
  container name sessions read after the press.

**Answers**

- R-QBE86: Cancel and the confirming answer sit at the ends, extra answers between them in the order added.
- R-0G28N: Extra answers act on the shown value, the first answer pressed wins, and focus never starts on one.
- R-70PPJ: Cancel may be relabelled or given its own hover help without changing what it does.
- R-45WFZ: A non-Cancel answer does nothing until a frame showing what the question now asks is on screen: when it
  opens, after a reword or a change to its live warning or launch, after its owner puts something beside it that must be
  seen first, after another launch that held a launcher confirmation's answers back ends, and after a refusal, whose
  reason must be on screen. A later click of a double-click answers nothing, Cancel included. A click whose press began
  before the frame with the current words gives no answer but Cancel.

**Bodies and presentations**

- R-4S1GB: A centered question's body is a view built once from the frozen value.
- R-JJ9F1: A body control is not an answer and sits in Tab order between the text and the answers.
- R-RAYAX: A body's host values are drawn by the feature through the host-text element.
- R-N8YZF: What a body view reads beyond the frozen value is the feature's to keep frozen.
- R-4V48E: Only centered questions take a body, top band, header tile, footer note, width and scroll stop. The top band
  keeps plain, non-interactive warnings above the scrolling body, readable without live announcements (whole-frame
  fallback per R-GN61V).
- R-DQ0GN: An option set on a question asked a way that ignores it fails a debug build.
- R-0WP18: A question is centered over a veil, anchored beside its control, or inline in its owner, with the same rules.
- R-BTVHC: Centered and anchored questions register Cancel for return from an approval card unless it drops unsaved
  writing, in which case they supply a neutral destination (R-EN4P4).
- R-4F46F: An inline question is not a layer; it takes focus unless the user moved on, and returns it inside its owner.
- R-KB8RG: Escape on an inline question is Cancel and does not reach the owner's dialog.
- R-930QX: Enter or Space on an inline question's answer other than Cancel acts only when the whole answer is in view in
  the frame on screen; otherwise it answers nothing and scrolls the answer into view if needed. Cancel and the
  question's link are held back only when wholly out of view, and so is every answer of a question on a session's row
  (detail).
- R-66F7N: An anchored question's text stops at about twelve lines; a host-value line scrolls instead.
- R-GQ2XD: An anchored question closes on a press outside it, its anchor and any menu opened over it, which nothing
  vetoes, when its subject is gone (for a question about a session's agent, also when that agent is replaced), when its
  anchor goes, and, for a terminal tab's close question, when the tab's shown name changes. A press on its anchor does
  not close it.

**Rewording in place**

- R-BW9DK: The centered bulk Stop, Delete, Restart/Replace, Suspend and Stop and suspend questions can be reworded in
  place. So can a single session's Delete when its environment reconnects (R-P529B). A host-level Delete sandbox or
  Delete container question holds Delete but keeps Cancel usable until the session read settles, then rewords once in
  place.
- R-DAVT7: A reword replaces the words, live checks and frozen value together. Layer, answers and focus stay.
- R-MND9D: A reword does nothing once the question closed or while an attempt is in flight.
- R-0Q647: Dismissing a bulk question returns focus where it was before it opened (R-DK175), whether asked from the
  marked bar or from the marked menu (confirming still moves focus to the marked count per R-WDCMN).
- R-16YDR: The bulk question gives its text a keyboard scroll stop when its rows can run past the dialog.

**Fallible answers**

- R-GYPW2: An answer that can fail keeps its question open and all answers frozen until it reports (except R-PT006).
  While it waits, a spinner and "Working…" appear above the answers. The line takes no input, focus or keyboard scroll
  stop. Screen readers announce it politely once per attempt. Success closes the question. Failure shows the reason in
  the question, re-arms Cancel at once and the other answers once the reason is on screen (R-45WFZ), except that an
  answer leaving it unknown whether its action took effect may close it instead (R-D49ES), and a refused sandbox removal
  that offers to forget the entry (R-ZSN74) is replaced by that question (R-TRBNN).
- R-TRBNN: Remove and confirmed **Forget this host** keep their questions open for timely refusals. A sandbox refusal
  offering to forget the entry replaces the question unless the user moved on (R-ZSN74). A continuing answer closes its
  question and clears the associated earlier Remove refusal. SSH Remove and confirmed Forget show neutral progress until
  the host goes, the matching late failure shows its reason, or a newer attempt supersedes the message. Machine deletion
  follows R-A7P8K.
- R-VMEW7: A focused answer keeps focus while busy unless moved; after a refusal, inline questions keep focus and
  centered ones move it to Cancel (R-HJR7J); once settled, Escape or fresh Enter on Cancel dismisses immediately, while
  non-Cancel answers wait until a frame showing the refusal is on screen before a fresh press retries or runs them. In
  an inline question, Enter or Space on an answer R-930QX holds back, Cancel included, first scrolls it into view
  (detail).
- R-HJR7J: After a refusal a centered question moves focus to Cancel, inside the question, unless the user has moved on
  since the answer was pressed (R-8E0C9).
- R-53Q3V: Presses on the busy question itself (including attempts to dismiss it) and macOS clicks that focus nothing
  count as moving on. The refusal leaves focus where it is, even on the re-armed answer, where a fresh Enter retries
  once the refusal is on screen (R-VMEW7).
- R-X70QV: Fallible answers exist only on inline questions and centered ones with the empty-click rule.
- R-JGR7C: An inline question's owner stays open while an attempt is unsettled.
- R-PT006: A centered question still closes when its subject goes (for a question about a session's agent, also when
  that agent is replaced) or the connection to the helm resets, mid-attempt too.

## Rules

### R-2JEE1: One way to ask

Every question the GUI asks the user goes through the prompt; there is no other way to ask. GPUI's native prompt
(`Window::prompt`, `AsyncWindowContext::prompt`) is banned in the GUI crates, and the prompt is the only type that
renders a question's answer buttons. A directly integrated agent's permission request is the agent's question, relayed
in its surface's ask bar (R-N40W8), not one the GUI asks; its option buttons answer the agent, not a prompt. So is a
form it asks the user to fill in (R-YC4WY), in its surface's own dock, and its buttons.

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
R-CYFE7. Each answer uses the warning shown at that moment. The warning sits beside the answers, outside the region the
question scrolls in. In a window so small that the whole launcher scrolls (R-GN61V), a changed warning is scrolled into
view without moving focus.

The failed run is the part that is not live. Replace with's warning reads the same for every failed direct agent not
shown as ended, so following a newer run would change what an answer stops without changing a word on screen. Once the
question is open it keeps the run R-2PHC8 names. Changes the warning does show, such as the source running again,
ending, or gaining or losing tabs, still update the answer. The launcher before submission holds no run, which R-2PHC8
accepts as a gap.

These updates apply only to the same agent. A replacement closes the old question even if it was waiting behind a
notice. Replace with keeps the edits, shows that the agent changed and requires a fresh press. Restart with must be
opened again because even identical settings now belong to another agent.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_late_tab_stays_in_view_beside_the_replace_answers,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_ignores_a_click_held_across_agents,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_waiting_replace_with_drops_the_old_agents_question,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_requires_reopening_for_a_replacement,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_changed_replace_warning_reveals_the_footer_once,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_warns_about_a_running_source_and_sends_its_guard,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_yolo_answer_follows_a_failed_source_that_works_again,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_yolo_answer_holds_the_failed_run_but_not_its_tabs,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_answer_follows_a_failed_source_that_works_again,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_yolo_answer_keeps_its_failed_run_across_a_restart,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_answer_keeps_its_failed_run_across_a_restart,
review

### R-2GRVD: Replace carries a rename

Plain Replace's guarded answer can carry over a concurrent rename. It keeps the original host incarnation, saved launch
choices, agent ID and Delete guard.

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

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_permission_switch_ignores_a_press_until_its_value_is_on_screen,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::the_tailscale_switch_ignores_a_press_until_its_value_is_on_screen,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::connection_updates_keep_rerun_and_remove_actionable,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_changed_host_target_needs_a_new_frame,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::a_rebuild_drawn_but_not_yet_shown_takes_no_key,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::a_click_held_while_build_becomes_rebuild_builds_nothing,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::a_row_without_a_build_that_goes_holds_back_the_builds_below,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::builds_drawn_again_after_another_page_take_no_press_until_shown,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_retry_drawn_but_not_yet_shown_takes_no_key,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_build_that_moved_under_the_pointer_takes_no_press_until_shown,
review

### R-TS3VJ: Shown, not drawn

The prompt's `when_shown` signal admits an action snapshot after presentation. GPUI can draw a dirty frame before
dispatching a key, so a handler for a newly drawn, not yet shown, frame may have to refuse the press. It is the one
frame callback the prompt holds an exception for, and the focus coordinator uses it for menu highlights too.

The callback runs at the start of the next frame request, before GPUI redraws a window that changed since, so a frame
drawn early for a key and replaced in that request still gets its callback though it never goes up. What the callback
admits must therefore still hold for the redraw that goes up in that frame's place, with no input between: a snapshot
kept with the frame's own handlers is replaced with them, a record keyed by what was drawn (the reword's wording
version) counts only for that key, and other state kept across frames is admitted only when a draw at the callback would
give the same (the slash menu's shown rows, their scroll and the attachment they were drawn over, R-51AQN, where a frame
the list scrolled past since only narrows the rows counted in view, and where the menu's place in the window, which only
a draw can tell, is checked when a row is pressed), or, for a link display's wait, when the last frame drawn showed the
display whole, with the wait started again if the redraw covers or clips it (R-E8249).

The shell tab close chord is such a handler: a press aimed at a tab drawn but not yet shown is refused even while that
tab's close button is enabled (R-M0DN7).

enforced_by: test:crates/gui/farhelm-gui/src/test_support.rs::show_next_frame_lets_a_reworded_question_answer,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_refuses_a_tab_shown_on_its_own_until_it_is_on_screen,
review

### R-2TZ5M: Live state may still refuse

Beyond the shown-frame check (R-TS3VJ), live state may also refuse a missing or unavailable target, for every control
that asks a question or sends a request. That includes the shell tab close chord while its close button is enabled: a
press whose tab is gone when the press is handled is refused (R-M0DN7). A question or request that goes ahead uses the
snapshot that admitted the press.

The host removal question gets one line from the live host as it opens. The menu's press check ignores the connection
phase and build, so the snapshot can be out of date. The question freezes that summary with the rest (R-CYFE7). Neither
field determines the target, the consequences or what the user agrees to.

The Hosts questions before deleting or suspending a sandbox or container also name the sessions a read after the press
found (R-8ZHNE, R-0RC7R, R-D008V; Delete fills them in once the read settles per R-BW9DK). The question freezes those
names with the rest (R-CYFE7). They claim no completeness and never narrow the target or the warning about every
session.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::host_confirmations_name_sessions_outside_the_sidebar,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::delete_after_listing_failure_keeps_the_warning,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_aimed_at_a_tab_that_has_gone_does_not_delete_the_session,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::remove_freezes_the_current_phase_with_the_shown_target, review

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

A centered question can put short warnings in the dialog frame's top band so that even a consequence of the last row is
visible before scrolling. The warnings are plain app text, read before the body (R-R6TZG), with no controls or live
announcements. The frame also takes the header tile, footer note, width and scroll stop (R-16YDR). Anchored and inline
questions take none of these or the body. The anchored look would restyle a body, and an inline question returns focus
itself only from its answers.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_questions_tile_note_and_width_reach_its_dialog_frame,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::the_top_band_stays_above_the_rows_and_changes_with_them

### R-DQ0GN: Ignored options fail loudly

Asking a question with an option its presentation ignores fails a debug build. Only centered questions take a body, top
band, header tile, footer note, width or scroll stop. Only inline questions take the loud look. Only centered and
anchored questions take `Question::refresh_on_change`, the empty-click rule, Escape-home or a named return control
(`Question::returns_to`). The check catches a move that would silently drop an option.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_centered_question_with_an_option_it_ignores_fails_a_debug_build,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_anchored_question_with_an_option_it_ignores_fails_a_debug_build,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_question_with_an_option_it_ignores_fails_a_debug_build,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_question_that_names_a_control_to_return_to_fails_a_debug_build

### R-0WP18: Three presentations, one set of rules

A question is centered over a veil, anchored beside the control it is about, or drawn inline inside the surface that
owns it (the launcher's YOLO question in its body), with the same rules in all three.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_anchored_question_sits_below_its_anchor_and_closes_like_a_menu,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::the_yolo_question_does_not_open_as_a_layer

### R-BTVHC: Returning to a question from an approval card

Even when a question starts on its confirming answer (R-YNKQ8), focus returning from an approval card (R-EN4P4) uses the
question’s safe-return control if its prior control is gone or destructive. Use Cancel unless it discards unsaved
writing, in which case use a neutral destination where Enter neither submits nor discards it. Cancel stays focusable
even while an answer is in flight. That keeps the return from reaching the question's container, where Enter can confirm
it (R-JM7S7).

An inline question has no layer of its own. In a dialog, its owner's layer supplies the safe-return control. On the
page, skip a destructive answer and use the page fallback in R-EN4P4.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_expiring_over_delete_returns_to_cancel,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_card_skips_a_cancel_that_discards_writing,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::denying_add_host_over_replace_returns_home,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_over_inline_replace_returns_home,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_over_an_inline_question_uses_the_owners_safe_return,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_expiring_after_the_prior_control_vanishes_returns_to_cancel,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_never_returns_to_a_destructive_questions_container, review

### R-4F46F: Inline questions

An inline question is not a layer: its owner decides where it is drawn, and the prompt decides how it looks and answers.
It takes focus on its starting answer when it opens, unless the user has moved on, and an answer returns focus to what
held it before, inside the owner's dialog. By default it records the currently focused control;
`ask_inline_returning_to` lets a caller pass the return focus handle explicitly (for example, a pre-press focus handle
in a dialog whose empty space takes focus, or a carried-forward handle when replacing an open inline question), and
passing `None` stores no return target (`Question::returns_to` stays rejected on inline questions, R-DQ0GN).

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_question_answers_once_and_returns_focus_inside_its_dialog,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_question_that_arrives_after_the_user_moved_on_waits

### R-KB8RG: Escape on an inline question

Escape on an inline question is Cancel and does not reach the owner's dialog. An inline question draws plain, or loud as
the YOLO confirmation is.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_questions_link_opens_without_answering_and_escape_on_it_cancels

### R-930QX: A key answers only what is wholly in view

Beyond R-G9KB0 and R-45WFZ: an inline question can stand in a region that scrolls, and scrolling back to read it can
leave focus on an answer that is partly or wholly out of view. Enter or Space on an answer other than Cancel acts only
when the whole answer is in view both in the frame last shown and in any frame drawn since (shown, not merely drawn,
R-TS3VJ). Otherwise it answers nothing and scrolls the answer into view if needed. A fresh press after the scrolled
frame is on screen acts. This holds for every inline question inside a `focus::scroll_region`.

Cancel and the question's link are held back only when they were last drawn wholly out of view, so a Cancel that is in
view, even partly, still acts at once after a refusal (R-GYPW2, R-VMEW7). Escape and pointer presses are not affected.
The session list scrolls its own rows (R-7XZJY), so a question on a session's row has the list's own check instead:
there an answer acts while any of it is in view. Accepted difference (R-KJ5VF): the same question can be held to the
stricter check on another surface.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_key_on_a_partly_hidden_answer_only_brings_it_into_view,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_whole_answer_at_the_regions_edge_answers_at_once,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_answer_scrolling_into_view_does_not_hold_back_another,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::tab_then_enter_answers_without_a_frame_between,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::cancel_answers_while_any_of_it_is_in_view,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::enter_cannot_confirm_a_sandbox_after_scrolling_the_answer_out_of_view,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::space_cannot_confirm_a_sandbox_after_scrolling_the_answer_out_of_view,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::enter_reveals_a_yolo_answer_after_the_listing_changed,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::enter_reveals_a_yolo_answer_below_a_row_still_in_view,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::cancel_scrolled_into_view_answers_before_it_is_on_screen

### R-66F7N: Anchored questions stay in the window

An anchored question's text stops at about twelve lines so its answers stay in the window. Its own words are always
whole, while a line naming a host value (a quoted session title) gives up the height and scrolls, with the wheel and
with Page Up, Page Down, Home and End from the answers, so the keyboard reaches it with no stop of its own.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_anchored_question_quoting_a_huge_title_keeps_its_answers_in_the_window

### R-GQ2XD: How long an anchored question lives

An anchored question closes when the user presses outside it, its anchor (the control it hangs from) and any menu opened
over it (the all-tabs list, R-HGHZ2), which nothing can veto, when its subject is gone, and when its anchor goes, even
while its subject is still there: a question asked under the terminal's all-tabs button closes when that button hides,
although its tab still exists (R-2805S). A terminal tab's close question also closes, unanswered, when the tab's shown
name changes, although the tab and the anchor are still there (R-2805S). It does not move to the middle of the window. A
press on the anchor leaves the question open, so the anchor's own handler must allow for a question that is already
open, or it asks a second time.

A session's agent can go while the row stays. This closes a question about that agent, but leaves a shell tab's Close
question alone. A bulk question can be reworded instead (R-BW9DK).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_second_press_on_a_tabs_close_leaves_its_one_question_open,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_anchored_question_sits_below_its_anchor_and_closes_like_a_menu,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_closes_when_its_subject_is_gone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_question_goes_when_its_tab_does_wherever_it_hangs,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_question_goes_when_its_tab_is_renamed,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_question_goes_when_a_placeholder_learns_its_number,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_question_survives_a_change_of_position_with_the_same_number

### R-BW9DK: Rewording in place

The session list rewords an open bulk question in place when a target or its consequences change (R-G7ACS). This
includes a change affecting a whole environment, such as a host becoming unavailable for Suspend. An anchored or
centered session Delete also rewords in place when a reconnect withdraws the offer to delete the whole environment
(R-P529B). A host-level Delete sandbox or Delete container question also rewords once in place when its post-press
session read settles (R-8ZHNE, R-0RC7R), replacing its checking line with the frozen session names (or dropping it) and
releasing the hold on its Delete answer while keeping Cancel usable throughout.

Why: closing it and asking the replacement moved focus back to the starting answer on every listing change and could
take focus out of an approval card beside the dialog.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::host_confirmations_name_sessions_outside_the_sidebar,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::delete_after_listing_failure_keeps_the_warning,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_reword_changes_the_words_in_place_and_keeps_focus_where_it_is

### R-DAVT7: What a reword replaces

A reword replaces the title, the summary and lines, the top band, the body and the confirming answer's label and help
together with the frozen value and its live checks, so what is drawn and what the answers act on still match. The layer,
the answers and their focus handles stay, so focus does not move.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_reword_changes_the_words_in_place_and_keeps_focus_where_it_is,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::the_top_band_stays_above_the_rows_and_changes_with_them

### R-MND9D: When a reword does nothing

A reword does nothing once the question has closed, and nothing while an attempt is in flight, since that attempt was
handed the old value.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_reword_after_the_question_closed_does_nothing,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_reword_waits_out_an_attempt_in_flight

### R-45WFZ: Answers wait until the question is on screen

Beyond R-G7ACS (a changed bulk target rewords the question and nothing dispatches by itself): an answer other than
Cancel does nothing until a frame showing what the question now asks is on screen. The wait starts when the question
opens and again after each reword, each change to the live warning or launch an inline question's answers carry, each
time an inline question's owner puts something beside it that the user must see first (the line about a dropped
template, R-5BEXS), each time another launch that held a launcher confirmation's answers back ends (R-G2CDR), and each
refusal, whose reason must be on screen. An ignored press isn't replayed. No question opts out. Shown, not drawn,
because GPUI draws a dirty window before it handles a key and shows that frame only at the next frame. The second and
later clicks of a double-click press no answer, so the click that raised a question, or that answered the one before it
in the same place, can't also answer this one. That includes Cancel, which leaves the question up to be read. A separate
click answers at once. Keys and a screen reader's press are never such a click. If the frame that shows the current
words came between the mouse button going down and coming up, an answer other than Cancel does nothing. Keys act as they
go down.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_takes_no_answer_until_it_is_on_screen,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_waiting_sandbox_answer_needs_a_frame_after_a_run_ends,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_answer_after_a_reword_acts_on_the_new_value_once_it_is_shown,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::the_second_click_of_a_double_click_answers_nothing,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_click_held_through_a_reword_answers_nothing_but_cancel,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_click_held_while_a_target_changes_stops_nothing,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_press_asks_before_creating_a_sandbox_with_cancel_focused,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::a_double_click_on_launch_leaves_the_yolo_question_unanswered,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_rows_unasked_delete_offers_the_whole_sandbox_delete,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::launch_without_waits_until_a_dropped_template_was_shown

### R-0Q647: Where the bulk question returns focus

Dismissing a bulk question, including when the last eligible host drops out, returns focus to where it was before the
question opened (R-DK175). This applies to the marked bar and the marked menu. The menu closes and restores pre-menu
focus before the question opens. Confirming still moves focus to the marked count (R-WDCMN).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_delete_question_lists_each_target_and_cancel_keeps_the_marks,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::under_the_macos_click_rule_cancel_returns_focus_where_it_was_before_the_press,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::the_question_closes_once_no_target_is_left,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::under_linuxs_click_rule_the_question_closing_with_no_target_left_recovers_focus,
review

### R-16YDR: The bulk question's scroll stop

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_given_a_scroll_stop_lets_the_keyboard_reach_its_text

### R-GYPW2: Fallible answers

An answer whose action can fail keeps its question open, every answer frozen, until the action reports how it went:
success closes the question as any answer does, and failure shows the reason inside it, arms Cancel again at once, and
arms the other answers once the reason is on screen (R-45WFZ) (the product's YOLO question "stays up with the reason"
when stopping to ask fails). A feature whose failed action may already have taken effect may settle the attempt as
closing, so its answer cannot act a second time on what the first left: the configuration import question closes on an
answer that leaves it unknown whether the import committed, and Settings reports that on its page (R-D49ES, R-5YFKT). A
refused sandbox removal that offers to forget the entry (R-ZSN74) is replaced by that question (R-TRBNN).

While an attempt is out, the question shows a spinner beside "Working…" above the answers. A screen reader announces the
words politely once per attempt, even when a retry says the same thing. The line takes no input, focus or keyboard
scroll stop and goes away when the attempt settles.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_failing_answer_keeps_its_question_up_with_the_reason,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_shows_progress_once_per_attempt,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_retained_question_only_animates_while_drawn,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_failing_confirming_answer_keeps_a_centered_question_up_with_the_reason,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_sandbox_no_key_can_confirm_is_forgotten_only_after_a_second_question

### R-TRBNN: Host remove is fallible

A timely refusal stays in the question. If the user has moved on when a sandbox removal offers to forget the entry, the
first question stays with the reason, and pressing its answer again asks (R-ZSN74).

When the helm answers at its reply bound that work continues, close the matching question (R-GYPW2). For confirmed
**Forget this host**, retire the associated Remove question or refusal dialog too. Cancel leaves that earlier refusal
alone. For an SSH removal, including one sent without asking, and for confirmed Forget, show neutral progress on the
host row. Replace it with the matching late failure reason or remove it when the host goes. An older result cannot clear
or replace a newer attempt's message. R-1AZV3 governs the notice while Hosts is closed. For a host whose removal deletes
its machine, the hosts list shows deletion and R-A7P8K governs late failure.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::only_the_current_removal_can_change_the_row,
test:crates/gui/farhelm-gui/src/hosts/forget/tests.rs::a_continuing_forget_closes_both_layers,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_failing_confirming_answer_keeps_a_centered_question_up_with_the_reason,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_sandbox_no_key_can_confirm_is_forgotten_only_after_a_second_question,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::the_offer_to_forget_waits_for_a_user_who_moved_on,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_deletion_the_helm_answers_at_its_bound_closes_the_question,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::a_late_removal_closes_the_question_and_says_so_under_the_row

### R-VMEW7: Focus during an attempt

A focused answer keeps focus while busy unless the user moves it. On macOS, clicking Delete sandbox can leave focus on
Cancel. After a failure an inline question leaves focus where it is, while a centered one moves it to Cancel unless the
user has moved on (R-HJR7J). A retry takes a fresh press on the answer.

Moving focus to Cancel prevents an accidental retry for a user who waited. Once the attempt has settled, Escape on the
question or a fresh press on Cancel dismisses it immediately, except that Enter or Space on an inline question's Cancel
that is wholly out of view first scrolls it into view (R-930QX). Non-Cancel answers do nothing until a frame showing the
refusal is on screen (shown, not merely drawn, as in R-TS3VJ and R-45WFZ), after which a fresh press on the refused
answer retries (for example, when intervening input left focus there, R-53Q3V) or on another enabled answer, such as
"Remove, don't ask again", runs that answer's action. In an inline question, such a press first scrolls the answer into
view if R-930QX holds it back, for example because the refusal pushed it down; a fresh press once that frame is on
screen then runs it.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_refused_question_takes_only_cancel_until_the_refusal_is_shown,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_fallible_confirmation_can_retry_after_a_refusal,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_failing_confirming_answer_keeps_a_centered_question_up_with_the_reason,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::cancel_in_view_after_a_refusal_answers_before_the_next_frame,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_answer_a_refusal_pushed_out_of_view_is_shown_before_it_retries,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::cancel_answers_while_any_of_it_is_in_view

### R-HJR7J: The move to Cancel respects a user who moved on

A centered question's move to Cancel after a refusal does not take focus back from a user who moved on, and the move
stays inside the question. Moving on here is the product's test (R-8E0C9), counted from when the answer was pressed.
Presses on the question itself count too (R-53Q3V).

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_refusal_moves_focus_to_cancel_only_while_the_user_has_not_moved_on,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::a_refusal_after_the_user_moved_on_leaves_focus_where_they_put_it

### R-53Q3V: Presses on the question count as moving on

With focus on the pressed answer, a press on the veil or the question's empty space, or an Escape or Close the busy
question held, leaves focus on that answer. Under the macOS click rule a click on another control during the attempt
also leaves focus there. Each counts as moving on (R-8E0C9), so the refusal leaves focus on the re-armed answer. Once
the refusal is on screen (R-VMEW7), a fresh Enter there retries the action (including a deletion) even if the
intervening press tried to dismiss the question.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::under_the_macos_click_rule_a_click_that_focuses_nothing_counts_as_moving_on,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_failing_confirming_answer_keeps_a_centered_question_up_with_the_reason,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_refusal_moves_focus_to_cancel_only_while_the_user_has_not_moved_on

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

A centered question still closes when its subject goes or the connection to the helm resets, mid-attempt too, and the
attempt's settling then does nothing. For the host remove confirmation the subject going is the success. A reset closes
it even while its subject and opener remain, as every open dialog starts over on a reset (R-2805S, R-KD04V); the user
redoes the action after reconnecting if it did not happen.

Why: no action tracks its own fate across a reset (R-2N7QS), so a question waiting on its request would never settle.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_centered_extra_answer_refusal_and_its_subject_going_mid_attempt
