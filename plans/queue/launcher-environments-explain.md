# Launching into a sandbox or container explains itself

The session launcher says what happened when a setting can't be saved, names the button you actually see, shows a
sandbox's size and a container recipe's real state, and acts only on what was on screen. The computer Farhelm runs on
has one name everywhere this plan touches, and the quick switcher finds it by that name.

## Goal

- You choose "Start, and don't ask again on this host", edit the launch while that is being saved, and the save fails:
  the launcher says so beside its main button, with the reason.
- After you cancel the question about creating a sandbox, the launcher has no leftover gap and no invisible Tab stop.
- Enter or Space on an answer of a question in a scrolling dialog, Cancel excepted, acts only when that answer is wholly
  in view and that view has been on screen. Otherwise the press only brings the answer into view. Cancel answers as
  before.
- Holding Escape to close one of the launcher's lists closes that list and nothing else. The launcher and everything
  typed in it stay. A fresh Escape still closes the launcher.
- Reset choices and Save as template do nothing while an answer to a YOLO or hook setup question is being saved.
- When a YOLO answer can't go ahead because the host or the launch changed, or a sandbox recipe's setup is still
  updating, the message asks you to press the main button by the name it has: Launch, Replace, Restart or Stop and
  restart.
- Launching while a recipe builds leaves no animation running behind the closed launcher.
- A long message in the progress pill ends in an ellipsis where it is cut.
- A press on the main button of Restart with or Replace with that was aimed at a connected host does nothing when the
  host has just gone to sleep. The screen then says that the host is suspended (or stopped, for a container), in Restart
  with too, and a press after that wakes it as before.
- Hovering over the closed Recipe field shows everything about a labeled recipe, its size included.
- The launcher says "Checking build status…" for a container recipe only while the answer is still to come. With no
  recipe chosen it says nothing about a build, a recipe the host doesn't offer is said to be unavailable there, and a
  status that couldn't be read is said to be so, with the reason.
- Restart with marks an edited wrapper prefix and edited custom permission flags as changed.
- The computer Farhelm runs on reads "Local (this machine)" (or its alias) in Restart with, the waiting line of a
  Restart or Replace, Rename, the unavailable session's card and the quick switcher. Typing "local" in the switcher
  finds its sessions.

## Outcomes

- `trailing-failed-retired-yolo-write-silently-dropped.md` (`fix code`, PR 1). When the save is refused and the question
  is gone, show the refusal in the launcher the way the success branch shows its notice.
- `trailing-cancelled-sandbox-inline-ghost-tab-stop.md` (`fix code`, PR 2). Give the sandbox question the is-it-open
  check its two siblings have, and update its two callers.
- `trailing-launcher-reset-choices-missing-busy-guard.md` (`fix code`, PR 2). Return early from the reset while either
  answer is out, as the neighboring actions do, and check both in the save panel.
- `trailing-yolo-refusal-hardcodes-press-launch-again.md` (`fix code`, PR 2). Insert the button's current name in the
  three messages, as the neighboring message does, and test one mode other than Launch.
- `trailing-hidden-launcher-retains-recipe-build-pulse.md` (`fix code`, PR 2). Drop the animation handle when the
  launcher is hidden, as the recipe settings page does.
- `trailing-progress-pill-line-clamp-missing-ellipsis.md` (`fix code`, PR 2). Add the ellipsis call beside the clamp,
  with a test for a long message.
- `trailing-scrollable-question-drawn-bounds-clipping.md` (`fix code`, PR 3). Require the button to be fully visible,
  judged after the pending scroll is applied, in the shared prompt code. The entry ties this to PR 6 of
  `questions-need-a-fresh-click`, which has landed. A smaller shape that fixes only partial visibility is not enough.
  The plan reads "after the pending scroll is applied" as "in a frame that has been shown", because the entry's
  complaint is a press "in the instant before a scroll is drawn". That reading accounts for much of the size over the
  entry's estimate.
- `held-escape-on-launcher-list-discards-draft.md` (`fix code`, PR 4). Arm the existing repeat guard when Escape closes
  a floating list, as is already done for submenus, with a test. **Size gate:** over about 100 lines (code, tests and
  docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the
  item back to the maintainer.
- `trailing-restart-with-wakes-host-shown-connected.md` (`fix code`, PR 5). Add whether the press wakes the host to what
  was shown, so that a press on an outdated button is ignored, with a test.
- `trailing-recipe-label-truncates-sandbox-size.md` (`fix code`, PR 6). Give the closed control the chosen recipe's full
  help, or let only the label shrink so the size always shows.
- `container-build-status-checks-forever.md` (`fix code`, PR 7). Show the checking text only while an answer is still
  due. With no recipe chosen show nothing, and with an answer lacking the recipe say it is not available on that host.
- `restart-with-omits-changed-marks.md` (`fix code`, PR 8). Add changed marks for the wrapper and for Custom flags,
  drawn beside their editors.
- `local-host-named-two-ways.md` (`fix code`, PR 9). Use the shared name in each of the places the entry lists and let
  the quick switcher's search match it. The entry asks to fix it together with the finding about the host name on the
  bulk question's skipped rows, which the queued plan `bulk-actions-cover-what-you-see` has in its PR 1. What is shared
  is one helper, and whichever plan lands second uses it.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided on 2026-12-24:

- "Should an action that fails, is refused or is dropped always say so where you are looking?" "Fix them all". Whatever
  was dropped or refused is reported where you acted. Applies to PR 1.
- "Should everything work with only the keyboard, and be read out by a screen reader?" "Fix them all". Applies to the
  leftover Tab stop in PR 2.
- "How far should “ignore stray input everywhere” reach?" "Go with the council's opinion.", which was to fix these.
  Applies to the reset in PR 2, and to PRs 3 and 5.
- "Should every message that says something untrue, or gives advice that can't work, be corrected?" "Fix them all": each
  gets the smallest correction that makes it true. Applies to the button name and the pill in PR 2, and to PRs 6 to 9.
- "Should these internal loose ends be tidied, although nothing goes wrong today?" "Fix the six small ones, drop the
  rest". Applies to the animation in PR 2.
- Rows (PR 3): asked whether Enter may still answer a YOLO question on a session's row when only part of the button is
  visible, the maintainer chose "Leave rows as they are" (`row-question-visibility`).
- Wording (PRs 1 and 3): the maintainer approved the new texts of R-W3WBW and R-Y0FQK as "Must change" quotes them, and
  the new texts of R-NEW and R-VMEW7, including that Cancel and a question's link still act when only part of them is
  visible.
- The held Escape (PR 4) was recorded without asking, because R-X7RG1 already says what must happen.

Planner's choices, each open to a better reason found while building:

- PR 1 leaves the copy of the refusal on the host's row in Hosts. The finding suggested removing it, the outcome does
  not ask for it, and an open question's refusal leaves the same copy today.
- PR 2 draws the two YOLO messages with the button's name as it is at that moment, like the neighboring hook setup
  message. A name stored with the message would go wrong when the agent starts or stops working ("Restart", "Stop and
  restart").
- PR 3 applies the new check to every answer except Cancel. Cancel and the question's link keep today's check, which
  holds back only a press on one that was last drawn wholly out of view. Neither can bill, stop or delete anything, and
  a refusal must never make Cancel wait (R-GYPW2, R-VMEW7).
- PR 3 makes no exception for an answer that its region can't show whole. The outcome asks for full visibility without
  one. By reading, the case can't arise: the window is at least 560 pixels high (R-A373P) and the launcher's notices may
  take 24% of the dialog's area, far more than one button. If building shows a supported window where an answer doesn't
  fit, that is a block, not a reason to add the exception.

- PR 4 guards every layer that takes no focus, not only the launcher's lists, because they all close through the same
  code and the reason is the same for each.
- PR 6 takes the entry's first form, the full help. Letting only the label shrink would change how the shared select
  lays out its words.
- PR 5 gives Restart with the host's state in words. Without them the second press would wake a host that the screen
  never called suspended. Replace with already has them.
- PR 7 shows the reason when the build status could not be read. No answer is due then, so "Checking…" would be untrue,
  and "isn't available" would treat a failed read as an answer (R-YAEY1).
- PR 7 reads the outcome's "With no recipe chosen show nothing" as nothing about a build. A container host that can't be
  used still gives its own reason then, because the launcher has to say why a host is unusable (R-CWJ7Q). The finding is
  only about the checking text.
- PR 8 says only "● Changed", without the old value, as the command tab's marks do, since both values can be long.
- PR 8 leaves the folded "More options" row as it is. It shows the wrapper's current value, and the entry asks for marks
  beside the editors.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-NEW,
  R-VMEW7.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/` unless they start with another top-level directory.

### PR 1: Say that the YOLO setting wasn't saved

`stop_asking_then_launch` in `launcher/view/yolo_question.rs` calls `attempt.failed(…)` for every refused write. An edit
drops the question (`Launcher::changed` clears `yolo`), so then nobody sees the reason.

In the `Outcome::Refused` branch, ask whether the attempt belongs to the launcher's open question
(`Attempt::belongs_to`). If it does, nothing changes. If the question is gone, store the sentence `stop_asking_failed`
builds in the field the success branch uses, `Launcher::yolo_setting_saved`. The footer already draws it beside newer
notes and refusals with the "Not launched." or "Restart error." lead, and the next edit or launch clears it. Put the
check on `Owner`, next to `stale_permanent_answer`; a plain Replace has no launcher and keeps its question, so it keeps
today's path. Give the field and its docs a name that covers both results. Keep the hold and its release as they are.

Not built: a second notice, a retry button, or a change to what Hosts shows.

Test in `launcher/yolo_tests.rs`, beside `the_launcher_holds_still_while_stop_asking_is_out`: edit the name while the
write is out, refuse it, and find the reason in the launcher, no create sent, and Escape closing the launcher again.
`a_failed_stop_asking_starts_nothing_and_keeps_the_question` keeps covering the open question.

Keep the notice's element id `launcher-yolo-setting-saved` and its golden scene's name. Renaming them would touch the
goldens for nothing.

Edit R-W3WBW and R-Y0FQK as "Must change" says, add the new test to the `enforced_by` of both, and add their history
line.

Rules: R-0GZCQ, R-Y0FQK, R-W3WBW, R-JGR7C, R-GYPW2, R-N9C6S.

### PR 2: Five small launcher fixes

- **Leftover stop.** `Launcher::sandbox_inline` in `launcher/view/sandbox_question.rs` takes `cx` and filters with
  `Inline::is_open`, as `yolo_inline` and `hook_inline` do. Its two callers are in `launcher/view.rs`: the notices and
  `notices_stop`. Test in `launcher/sandbox_view_tests.rs`: after Cancel, no "Creation confirmation" region exists and
  Tab goes from control to control.
- **Reset and Save as template.** Name the condition `yolo_in_flight(cx) || hook_write_in_flight(cx)` once, as a method
  on `Launcher`, and use it in the three places that write it out today (the dismissal hook, `cancel` and `render`).
  `reset_choices` returns early on it, and `open_save_panel` in `launcher/view/save.rs` checks it instead of only its
  first half, which is how the bug came about. Test: click Reset choices before the redraw that makes it busy
  (`test_support::click_before_redraw`) with a permanent YOLO answer out; the draft and the question stay. Do the same
  for Save as template with a hook setup write out.
- **The button's name.** `yolo_installation_refusal` and the "Your session settings changed" note in
  `launcher/view/yolo_question.rs` are stored as finished sentences. Store which of the two applies in `Note` and build
  the words where `render` reads `Note::WakeRefusal`, with `Launcher::verb`. The third message, "Recipe setup details
  are still updating…" in `launcher/view/sandbox_question.rs`, exists only in New and Clone, whose button is always
  "Launch": insert the verb when it is stored. Test in `launcher/yolo_tests.rs`: with Replace with, a permanent answer
  refused for a changed host says "Press Replace again". The existing "Launch" assertions stay.
- **Animation.** `submit` and `begin_host_wake` hide the launcher but keep it for the reply. Add a small helper on
  `Launcher` that lets go of `RecipeBuilds.pulse` and closes the layer, call it from those two, and let its docs give
  that reason. `cancel` and `template_saved` close the launcher for good, so its handle goes with it; leave them alone.
  A launcher that comes back takes the handle again when it draws. Test in `launcher/recipe_build_tests.rs` with
  `ticker::animation_subscribers`: launch with one recipe built and another building; nothing subscribes while the
  launcher is hidden.
- **Ellipsis.** Add `.text_ellipsis()` beside `.line_clamp(MESSAGE_LINES)` in `launcher/pill.rs`. Test with the real
  text system (R-VE9DD) that a message longer than two lines paints an ellipsis and keeps its full accessible name.

Not built: a change to other messages that say "launch again". Those in New and Clone name their button correctly, and
the one in `environment_ui.rs` about a host suspended again names no button.

Rules: R-R6TZG, R-169ME and R-E3V4R (first item), R-JGR7C, R-7P3DR and R-QGM1Z (second), R-V600X (third), R-YHQG8 and
R-S3PJN (fourth), R-E733N (fifth).

### PR 3: An answer counts only when you can see all of it

`inline` in `prompt.rs` stops Enter and Space on a focused answer when `focus::fully_clipped` says no part of it was
drawn in view. One visible pixel is enough to pass, and a frame drawn only to handle the key counts as seen.

- **Wholly in view.** Beside `focus::fully_clipped`, let the coordinator also say whether a control lies wholly inside
  each enclosing scroll region, by its top and bottom edges and with a tolerance below one pixel. Reveals only scroll
  vertically. Compare the control itself, without `REVEAL_MARGIN`, or a fully visible answer near the edge would lose a
  press. Share the lookup and the geometry of the two questions.
- **Shown, not only drawn (R-TS3VJ).** Keep one `ActionFrame<bool>` in `Prompt` for each answer other than Cancel,
  holding whether that answer is wholly in view, so that a change in one answer's visibility never holds back another.
  Capture each on every draw, one caused by scrolling alone included, from an element prepainted after the answers,
  since bounds are known only then. `ActionFrame` reuses an unchanged snapshot, so Tab followed at once by Enter keeps
  working while nothing scrolls, and an idle question asks for no frames.
- **The guard.** Enter or Space on an answer other than Cancel acts when that answer's own snapshot has been shown and
  says that it is wholly in view. On Cancel and on the link, today's `fully_clipped` check stays, with no wait for a
  frame. So neither a refusal nor a change in another answer's visibility makes Cancel wait.
- **A stopped press** calls `reveal_control` as today. A press after the frame with the revealed answer is on screen
  acts.

Add the new rule, edit R-VMEW7 as "Must change" says, and add the history line there. The docs of `inline` then cite the
new rule and explain only the mechanism. Correct the part of them that says the session list's row question works the
same, and the docs of `row_question` in `session_list/replace_yolo.rs`, which say the same from the other side.

Not built: a change to the check on a session's row (`SessionList::reveal_answer`), which the maintainer left as it is.

Other inline questions get the guard too wherever they stand in a scroll region: in Settings, before deleting a leftover
sandbox or container, and in Trash. A custom agent's Delete, the recipe editor's question before leaving (Add host shows
that editor too) and the interrupted session's card also ask inline, and so does Replace from an open session's header,
below that header. For each of them, find out whether it stands in a scroll region, and if so check that an answer fits
there at the smallest window.

Tests: extend `check_hidden_creation_answer` in `launcher/sandbox_view_tests.rs` with a partly clipped answer, and with
a second key sent before a frame is shown (`cx.simulate_keystrokes` doesn't advance one, `test_support::keys` does). Add
in `prompt_tests.rs`:

- a visible answer within the reveal margin acts at once;
- a second answer comes wholly into view in a frame not yet shown: Enter on the answer that was whole all along acts;
- Tab then Enter without a frame between still answers;
- a refusal pushes the confirming answer out of view while Cancel stays in view: Enter on Cancel with no frame between
  closes the question;
- a refusal, already on screen, that pushed the retry answer out of view: Enter on that answer only reveals it, and a
  press once the scrolled frame is on screen retries;
- a partly clipped Cancel still acts, one wholly out of view is only revealed, and Escape cancels at once in both cases.

All existing question tests must stay green, the row question's in `session_list/lifecycle_tests.rs` included.

Uncertain: whether the element that captures the snapshots sees this frame's bounds for every control. `focus::record`
runs while each control is prepainted, so an element after them should. If not, let the coordinator store the state.

Rules: R-G9KB0, R-TS3VJ, R-YT23K, R-45WFZ, R-GYPW2, R-VMEW7, R-SDZDW, R-4XB1H, R-7XZJY, R-S3PJN, R-1FQYB, R-3R00D,
R-6A4K7.

### PR 4: A held Escape closes one list

`close_taking` in `layers.rs` calls `focus::note_closing(true, …)` when Escape closes a submenu whose trigger holds
focus. The launcher's lists are `Popover::floating` layers. They never take focus either, but they aren't submenus, so
nothing remembers the Escape and its first repeat reaches the launcher.

Widen that condition to any closed layer that takes no focus, keeping the trigger check for submenus. Keep passing
`true`, which swallows only the held key, so a quick second Escape still closes the launcher (R-RPNXY). The one
exception is a menu, which is a direct agent's slash menu: pass `false` there. When no layer that takes focus is left
open, a second tap within half a second then goes nowhere either (R-REG31). Take the difference from the layer, for
example a flag its opener sets; the slash menu's opener is in `direct_agent/slash.rs`. The block runs only for
`CloseCause::Dismissed`, so Tab, a pick and a press outside are unaffected. Rewrite the comment above it to cite R-X7RG1
and R-RPNXY, and correct the docs of `close_as`, which say that a close returning no focus swallows nothing.

A direct agent's slash menu is such a layer too, so an Escape held to close it no longer goes on to the draft or the
turn. R-REG31 already says so. For the transcript's and the terminal's link displays only the held key is swallowed.
They are no dialog or menu, so a fresh Escape right after one stays ordinary input, as today (R-6V6DF).

Tests: in `launcher/folder_list_tests.rs`, beside `escape_and_tab_close_the_list_first`, press Escape once fresh and
once held (`test_support::press`): the list is closed, the launcher and its draft stay, and a fresh Escape closes it.
Repeat for the host picker. In `direct_agent/tests.rs`, press Escape over the open slash menu once fresh and once held:
the draft and the running turn stay, and a quick second tap goes nowhere. After a link display, a held Escape does
nothing more and a quick fresh one still acts. Add the tests to the `enforced_by` of R-X7RG1, R-RPNXY, R-NE0C2, R-REG31
and, for the slash menu's, R-51AQN, each where it fits. Edit R-B6QNX as "Must change" says, and add the slash menu's and
the link display's tests to its `enforced_by`. Existing tests that press Escape twice without moving the clock may need
a clock step. Watch the size gate.

Rules: R-X7RG1, R-RWZ0K, R-NE0C2, R-RPNXY, R-B6QNX, R-X9JFN, R-QHC43, R-51AQN, R-DBDAA, R-REG31, R-6V6DF.

### PR 5: Restart and Replace don't wake a host unseen

`SourceAction` in `launcher/view.rs` is what a press in Replace with and Restart with compares with the screen. Add
whether the press would wake the host: `LaunchDraft::can_wake` on `chosen_host`, as `default_folder_target` does for New
and Clone. `render` records it, and `shown_consent` also requires that it equals the current value. That covers a click
on the old button and Enter, since both go through `shown_consent`. The answers to the launcher's questions don't, and
keep the wake they already record. Update the docs of `SourceAction` and `shown_consent`.

Restart with must also show the state. `Launcher::target` names its host from the session row, without the "(Suspended)"
that `host_name_with_phase` gives the other modes. Append the phase there too while the registry lists the chosen host
and it isn't connected. Split the suffix out of `host_name_with_phase` so that both share it. The held Host field, its
help and the main button's accessible name all come from `target`, so all three follow. PR 9 changes the name in the
same place and keeps the phase after it.

Not built: a new notice about waking.

Tests in `launcher/restart_with_tests.rs` and `launcher/replace_with_tests.rs`: with everything ready on a connected
sandbox host, push the suspended host and click before the redraw: no resume and no launch is sent. After the next frame
the same press sends the resume. In Restart with, check before that second press that `launcher-host-held` and the
button's accessible name say the host is suspended. Repeat it with a stopped container, which is never called suspended
(R-0H0EZ). `launcher/wake_tests.rs` has the host states. Add the tests to R-XRNS6's `enforced_by`.

Rules: R-XRNS6, R-G9KB0, R-6J06Y, R-6S5D7, R-2PHC8, R-MSEN9, R-2YBBH, R-KJ5VF. R-NX2GG doesn't excuse this press:
R-XRNS6 names Replace with and Restart with, the helm would accept the press, and a billed wake isn't trivially undone.

### PR 6: The closed Recipe field tells all

`build_placement_controls` in `launcher/destination_rows.rs` gives each option the full help from `recipe_choice_help`
and the closed control only the general line. While building the options, keep the help of the chosen recipe and give it
to the closed control, with its own element ids. The general line stays when no recipe is chosen, when the chosen one is
gone, and, as `recipe_choice_help` decides, for a recipe without a label or a refusal. The template editor shares the
function and gets the same. The doc comment on `recipe_words` in `environment_ui.rs` then holds for the closed control
too; say so there.

Test in `launcher/sandbox_view_tests.rs`, beside `labeled_recipes_are_chosen_by_name`: with a long label, the closed
field's help contains the name, the label and the size, and follows a change of recipe.

Rules: R-X40DV, R-3PHWN, R-C2J4H.

### PR 7: Say when a container recipe isn't available

`place_note` in `launcher/view/placement.rs` shows "Checking build status…" whenever the store has no row for the recipe
and host. Decide in this order, after the host's own reason, which stays first:

- No recipe chosen (`target.recipe()` is empty): no note.
- A row exists: as today, also when it was kept across a failed refresh.
- No row: ask `settings::recipe_places`, which already tells the three states apart and which this launcher's
  `recipe_build.rs` uses:
  - `Unknown`: "Checking build status…".
  - `Unreadable`: "Couldn't load build status: <reason>", also after an earlier successful read. A failed read is never
    evidence that a recipe is gone (R-YAEY1).
  - `Listed`: "This recipe isn't available on <host>".

Keep the single-row lookup for the case with a row, and call `recipe_places`, which copies the rows, only without one.
The "isn't available" words live in `LaunchPlaceNote` in `environment_ui.rs`, the one home of provider wording
(R-C2J4H). The failure's words are the same for every provider. The host and the reason are host text. Nothing about the
launch or its refusals changes.

`lingering_warning`, drawn right after the note, is about the host and stays as it is. Its tests expect the note, so
they need a chosen recipe.

Hosts, recipes and their places are pushed separately, so the note can say "isn't available" for the moment between two
pushes. It corrects itself and Launch doesn't depend on it. Say so in the function's docs.

Edit R-2D97P as "Must change" says, and add the new tests and the existing `no_note_once_the_container_host_is_gone` to
its `enforced_by`.

Tests in `launcher/environment_view_tests.rs`: each case; a successful read followed by a failed one, which gives the
failure without a row for the recipe and the kept status with one; and no recipe chosen on a host whose Podman check
failed, which still gives the host's reason; and a recipe that is ready there but whose last Rebuild failed, which gives
that failure. `the_note_follows_the_recipe_place` starts from an empty collection that has arrived, so its first
expectation changes, and it needs a start before the first push.
`a_new_environment_without_a_recipe_is_named_without_one` in `launcher/sandbox_view_tests.rs` gains the missing note.

Rules: R-2D97P, R-YAEY1, R-W9HNJ, R-0GZCQ, R-CWJ7Q, R-WVPRC, R-C2J4H, R-48XTJ, R-R6TZG, R-0YRVA, R-CNX5B.

### PR 8: Mark every edited setting in Restart with

Add `Wrapper` and `Flags` to `Changed` in `launcher/view/changed.rs`. Compare the `wrapper_prefix` and
`permission_flags` that `LaunchDraft::agent_selection` (`launcher/request.rs`) returns with the stored launch's, as
`restart_edit` does for the main button, so that the mark and the button agree on what counts as an edit. Don't parse a
second time. `agent_selection` turns text that doesn't parse into none, so such text needs its own check and counts as
changed: `wrapper_error` for the wrapper, and for the flags the check the launch refusal makes. One exception comes
first: a wrapper whose text is still exactly what the editor opened with (`joined` of the stored words,
`launcher/draft.rs`) is never marked, whether or not it parses. A stored prefix may be over today's limits or hold an
unmatched quote (R-NQHRB), and nobody edited it. When a stored word holds a space, the main button can count the
untouched text as an edit, as it does today; the mark is right there, and the button is not this plan's. Draw the marks
with `changed_marker`: the wrapper's under its editor in `launcher/view/more_options.rs`, the flags' under theirs in
`flags_editor` in `launcher/view/choices.rs`. The flags editor shows only while Custom is chosen, and so does its mark.

Tests in `launcher/restart_with_tests.rs`: editing the wrapper marks it and undoing the edit removes the mark; the same
for flags with the permission mode unchanged; clearing the wrapper marks it; a stored wrapper of more than 256 words has
no mark until it is edited; no mark in New.

Add the tests to R-RXD4A's `enforced_by`, which names only the command line's.

Rules: R-RXD4A, R-V600X, R-NQHRB, R-2NW45, R-63DTB, R-ZHZ9W.

### PR 9: One name for this computer

`identity::named` in `hosts/identity.rs` turns the helm's "this machine" into "Local (this machine)" once the registry
says the host is local. `session_list/bulk.rs`, `session_list/summary.rs` and `session_pane/details.rs` each build that
from the row and the registry with the same few lines. Others use the raw name.

- One helper in `hosts/identity.rs`, the home of host names, because the launcher and the session pane need it too: a
  session row and the registry in, the shared name out, or none when the helm sent none. It asks only whether the
  registry lists the row's host as local (`HostView::is_local`) and calls `identity::named`. Call it from the three
  files above, whose copies go. `bulk-actions-cover-what-you-see` PR 1 makes one helper of the same lines. If it has
  landed, use that helper and move it to `hosts/identity.rs` when it is elsewhere.
- Leave `session_list/replace_yolo.rs` alone. It prefers the registry's current name and has its own fallback, which is
  a different contract.
- Use it in `Launcher::target` in `launcher/view.rs` (Restart with's session, with PR 5's phase words after the name),
  `wait_line` in `session_list/outcome.rs`, `session_context` in `session_list/rename.rs`, and `Notice::of` in
  `session_pane/unavailable.rs`. Each keeps its own words for a missing name. `notice` then takes the ready name instead
  of the raw string; correct its docs, which say it shows the helm's name as sent.
- `ranked` in `session_list/quick_switcher.rs` matches the shared name, and `result_row` draws and marks the same one,
  so the marked letters are those that matched. Update the module docs, which say that matching uses the row's
  `host_name`. Both read the registry from the store the dialog already draws from. Ranking doesn't change. "this
  machine" still finds these sessions, because the shared name contains it.

Edit R-Q7T27 and R-GKGJR as "Must change" says, and add the new Rename and switcher tests to their `enforced_by`. The
launcher now chooses the local host's name itself, so add R-TNNA4 and R-SD8RV to `implements_rules` in
`crates/gui/farhelm-gui/src/launcher/CONTRACT.md`.

Not built: changes to approval cards, the trash dialog or rows' short names. Sessions in their own sandbox or container
keep their generated names here. That is another outcome, `environment-sessions-show-internal-resource-name.md`, which
changes three of the same places. If its fix has landed first, keep its labels and add only the local name.

Tests: the switcher finds and marks "local" and "this machine" for an unaliased local host, and an aliased one by its
alias (`session_list/quick_switcher/tests.rs`); one case each for the wait line, Rename, the unavailable card and
Restart with's button name; a remote host that calls itself "this machine" keeps that name. Goldens change only if they
draw the raw name.

Rules: R-TNNA4, R-Y12FT, R-KBCWJ, R-Z5PDW, R-6HPXC, R-5Z8ZW, R-GKGJR, R-Q7T27, R-HT9A2, R-2YBBH, R-4WWSV, R-4THBT,
R-SD8RV, R-PBV73, R-Y97EV, R-RVVD7.

## PR stack

| # | Bookmark                  | Findings                                                                                                                                                                                                                                                                    | Size                 | Rule files                                                                                                                                                                                                                              |
| - | ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `yolo-save-failure`       | `trailing-failed-retired-yolo-write-silently-dropped`                                                                                                                                                                                                                       | ~60 lines            | `CONTRACT/launch-agent-options.md` and the root history                                                                                                                                                                                 |
| 2 | `launcher-small-fixes`    | `trailing-cancelled-sandbox-inline-ghost-tab-stop`, `trailing-launcher-reset-choices-missing-busy-guard`, `trailing-yolo-refusal-hardcodes-press-launch-again`, `trailing-hidden-launcher-retains-recipe-build-pulse`, `trailing-progress-pill-line-clamp-missing-ellipsis` | ~150 lines           | none                                                                                                                                                                                                                                    |
| 3 | `answers-in-full-view`    | `trailing-scrollable-question-drawn-bounds-clipping`                                                                                                                                                                                                                        | ~125 lines           | `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` and its history                                                                                                                                                                         |
| 4 | `held-escape-one-list`    | `held-escape-on-launcher-list-discards-draft`                                                                                                                                                                                                                               | ~60 lines, gate ~100 | `crates/gui/farhelm-gui/src/focus/INTERNALS.md`; `enforced_by` in `CONTRACT/keyboard-focus.md`, `CONTRACT/launcher-flow.md`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md` and `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` |
| 5 | `no-unseen-wake`          | `trailing-restart-with-wakes-host-shown-connected`                                                                                                                                                                                                                          | ~65 lines            | `enforced_by` in `CONTRACT/helm-connection.md`                                                                                                                                                                                          |
| 6 | `recipe-field-help`       | `trailing-recipe-label-truncates-sandbox-size`                                                                                                                                                                                                                              | ~50 lines            | none                                                                                                                                                                                                                                    |
| 7 | `recipe-unavailable-note` | `container-build-status-checks-forever`                                                                                                                                                                                                                                     | ~55 lines            | `CONTRACT/launcher-flow.md`                                                                                                                                                                                                             |
| 8 | `restart-with-marks`      | `restart-with-omits-changed-marks`                                                                                                                                                                                                                                          | ~65 lines            | `enforced_by` in `CONTRACT/sessions-lifecycle.md`                                                                                                                                                                                       |
| 9 | `one-local-name`          | `local-host-named-two-ways`                                                                                                                                                                                                                                                 | ~130 lines           | `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, manifest in `crates/gui/farhelm-gui/src/launcher/CONTRACT.md`                                                                                                                   |

PR 9 keeps the phase words that PR 5 adds to Restart with's host name. Otherwise the PRs don't build on each other, and
a block in one leaves the others free to land.

## Dependencies

None.

Shared text with queued plans, to merge in either order:

- `bulk-actions-cover-what-you-see` PR 1: the helper for the shared host name (PR 9 here).
- `replies-match-session-changes`: it gives sessions in their own sandbox or container the sidebar's label in the
  switcher, Rename and the wait line (PR 9 here).
- `containers-leave-nothing-behind` PR 5: `place_note` and its words. It changes the notes for a recipe with a row; PR 7
  here changes only the case without one.
- `launch-answers-tell-the-truth`: `submit`, `open_save_panel`, `shown_consent` and the main button's handler in the
  launcher, and the YOLO question. It adds conditions of its own. Keep both.
- `sandbox-setup-recovers`: which hosts the launcher refuses to wake, and the recipe build rows. PR 5 here asks
  `can_wake`, whatever that plan leaves it answering.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/launcher-environments-explain`: after claiming the plan, find its directory with
`cargo xtask records path plan/launcher-environments-explain`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/launcher-environments-explain/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-launcher-environments-explain-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-0GZCQ, R-97RYH: a failed operation shows an actionable error where the user acted, and nothing closes as if it had
  worked.
- R-Y0FQK, R-W3WBW: a launch changed under a YOLO answer starts nothing and says why, and so does a failed "stop
  asking".
- R-V6G9Y, R-1QBY8, R-M95NG, R-0AXBD, R-NDFEJ, R-YA7TT: the YOLO question's answers, their order, and what an answer
  covers. It may still wake a suspended host it named.
- R-JGR7C, R-7P3DR, R-MC5FK: the launcher stays open, and its controls busy, while an answer's write is out, also after
  an edit took the question away.
- R-GYPW2, R-45WFZ, R-VMEW7, R-KB8RG, R-HJR7J, R-4F46F, R-53Q3V, R-0WP18, R-0G28N, R-QBE86: a failed answer keeps its
  question and the focus where the rules put it, answers other than Cancel wait until the current words are on screen,
  and Cancel in view and Escape act at once.
- R-G9KB0, R-TS3VJ, R-YT23K, R-DT3YT, R-2TZ5M: input acts on the frame that was shown, or is ignored. R-5NHH8's accepted
  early input doesn't cover this guard.
- R-P2EH0, R-QH32R: Enter still acts on an arrow-key highlight that its list has scrolled out of view.
- R-3R00D, R-6A4K7, R-J71VR: what is on screen comes from `when_shown`, a redraw asked for during prepaint is dropped,
  and only the coordinator moves focus.
- R-A373P: an answer has to fit its region in the smallest window.
- R-SDZDW, R-4XB1H, R-7XZJY, R-W4PPP, R-FSJA7: reveals work from the drawn positions, scroll the least distance, leave
  virtualized lists to themselves, and keep every question usable by keyboard.
- R-1FQYB, R-H5QV0, R-NHF77, R-2BNDN: the sandbox question, its answers, its scope and the one setting that skips it
  don't change.
- R-X7RG1, R-RWZ0K, R-NE0C2, R-RPNXY, R-B6QNX, R-D5KC3, R-9TKH5, R-88QMK, R-FXEER, R-V3TH6: one layer per Escape, no
  choice changes, and a fresh Escape closes the next layer.
- R-DBKX9, R-G5V54, R-Y35VV: a layer's dismissal hook still decides, Escape passes over the drag-copy notice, and
  dictation keeps its own place in the order.
- R-X9JFN, R-QHC43, R-51AQN, R-DBDAA, R-REG31, R-TJPYT, R-6E7NY: after Escape closes the slash menu with nothing else
  open, the held key and a second tap within half a second reach neither the draft nor the turn.
- R-6V6DF: any other fresh press after a dismissal, such as after a link display closes, is ordinary input.
- R-KJ5VF: the same question behaves the same on every surface. The maintainer accepted the difference for questions on
  a session's row (R-NEW).
- R-D3VYB: deleting a leftover sandbox still asks first.
- R-5BEXS, R-SK9D8, R-ZZS4P, R-0Y1C2, R-NGHY8: a hook setup answer acts on the destination and permission shown with it,
  and keeps its warning and its wait.
- R-9K1CK, R-DJG9G, R-YNKQ8, R-VHSJ2: a held Enter answers no question, and each question still starts on the answer it
  starts on today.
- R-1AA63, R-8E0C9, R-KR9GC, R-2805S, R-DK175: no new focus moves, and nothing closes a layer it didn't open.
- R-XRNS6, R-6S5D7, R-2PHC8, R-MSEN9, R-9BG71, R-397JH, R-KJ5VF: Replace with and Restart with act only on the action
  and consent already shown, the same from the button and from Enter.
- R-6J06Y, R-MQ2SJ, R-B4C16, R-EZK2T, R-VQZWW, R-H7CQF, R-HPPWE: a seen press on a suspended host still wakes it once
  and launches, and a failed wake returns the draft with its reason.
- R-4TF9J, R-JGN2F: Farhelm never resumes a sandbox by itself.
- R-0H0EZ, R-ESEV3, R-27AG8: a stopped container is called stopped, never suspended, and one that starts is called
  starting.
- R-19H3A, R-8885F: a refusal or invalid text stops nothing, and Replace with keeps its destination.
- R-2ZPSB, R-WEMXD: a YOLO answer stays bound to the installation it named.
- R-2YBBH, R-A646P, R-V600X: Restart with keeps its host visible and in the main button's accessible name, which starts
  "Restart" or "Stop and restart".
- R-TFC91: "Restart error." leads a refusal in Restart with, "Not launched." elsewhere.
- R-QGM1Z: what Reset choices restores.
- R-S5F31, R-1ZYR9, R-G2CDR, R-CQBAQ, R-JEQ5E: a hidden launcher comes back with its draft and its error.
- R-X40DV, R-MGEX3, R-3PHWN, R-4J7VJ, R-07RYQ: recipes show their size and label, a label never identifies a recipe, and
  the closed field keeps its help in every state.
- R-2D97P, R-CWJ7Q, R-WVPRC, R-Y8CT1, R-88QNM: the host's own reason comes first, and readiness is per recipe and place,
  as pushed.
- R-0YRVA, R-CNX5B, R-Y88XN: a failed Rebuild or an outdated image is still said, before ready or built on first launch.
- R-YAEY1, R-W9HNJ: a failed read is never an empty collection or proof that a recipe is gone.
- R-HD03Q, R-CTE70, R-G5AX6: the name of a new environment in the main button and the notes on billing and preparation
  stay.
- R-B0KFE, R-JWW47, R-RHA5A: recipes that can't be chosen keep their reason, and the template editor doesn't check
  readiness.
- R-C2J4H, R-H9ZJQ, R-48XTJ: provider wording stays in the one wording module, with no provider compared elsewhere.
- R-BN9KY, R-7KPFS, R-N9C6S, R-V21EK, R-95RYK: names, labels and reasons that come from a host stay host text in every
  sentence and help.
- R-RXD4A, R-XF9CS, R-ZHZ9W: Restart with marks edited fields. What the folded More options row shows doesn't change.
- R-NQHRB, R-2NW45, R-63DTB, R-P2C21, R-QTED7, R-2EJVX, R-EK891, R-VZFNF, R-6928T, R-9C8NF, R-7EHPA, R-MP85E: wrapper
  and custom flags have one parser and are kept as today. A stored wrapper may be over today's limits and stays valid
  for its session.
- R-TNNA4, R-1BKS4, R-Y12FT, R-Q8MNT, R-SD8RV, R-0380F, R-G048R, R-PBV73, R-FP9RZ, R-3YMM2, R-6KH77, R-XXTAK: the
  display name of the local host, the short name only in rows, the alias everywhere, and generated names left as they
  are.
- R-Y97EV: a host whose place is unknown is not called local.
- R-KBCWJ, R-Z5PDW, R-6HPXC, R-5Z8ZW, R-4F4BY, R-7W7CZ, R-GKGJR, R-SXMET, R-H800G: what switcher rows show, search, mark
  and rank, with the registry as the store holds it.
- R-HT9A2, R-4THBT, R-4WWSV, R-N3XXK, R-RVVD7, R-CA47T, R-HBM0E: Rename's context line, the wait line and the
  unavailable card keep their place and behavior.
- R-E733N, R-YHQG8, R-S3PJN, R-VE9DD, R-SAMRN: the progress pill, animation only for what is drawn, `when_shown` as the
  only frame callback, the real text system in layout tests, and stable element ids.
- R-R6TZG, R-169ME, R-QXVGM, R-E3V4R, R-73S9R, R-KNSJK: messages reach assistive technology, stay beside the actions and
  keep their colors, and the notices are a Tab stop only while there is something to scroll.

### Must change

The maintainer approved the texts of R-W3WBW, R-Y0FQK, R-NEW and R-VMEW7 on 2026-12-24, as quoted here. That settles
what no outcome does: that a question on a session's row keeps its own check, and that Cancel and the link keep today's.
R-2D97P, R-Q7T27 and R-GKGJR follow from an outcome's Decision and Completion criteria, and R-B6QNX from R-REG31 and
R-6V6DF, which stay as they are. In the new rule, R-NEW stands for the ID to mint. A text that has changed on `main`
meanwhile gets only the change described here and keeps its other words. Any other rule whose text would become untrue
is a finding for the spec-compliance review, not an edit to make in passing.

**New rule R-NEW**, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, PR 3. No current rule; today only the docs of
`inline` say it. The summary goes under "Bodies and presentations", after R-KB8RG:

> - R-NEW: Enter or Space on an inline question's answer other than Cancel acts only when the whole answer is in view in
>   the frame on screen; otherwise it answers nothing and scrolls the answer into view if needed. Cancel and the
>   question's link are held back only when wholly out of view, and so is every answer of a question on a session's row
>   (detail).

Detail:

> ### R-NEW: A key answers only what is wholly in view
>
> Beyond R-G9KB0 and R-45WFZ: an inline question can stand in a region that scrolls, and scrolling back to read it can
> leave focus on an answer that is partly or wholly out of view. Enter or Space on an answer other than Cancel acts only
> when the whole answer is in view both in the frame last shown and in any frame drawn since (shown, not merely drawn,
> R-TS3VJ). Otherwise it answers nothing and scrolls the answer into view if needed. A fresh press after the scrolled
> frame is on screen acts. This holds for every inline question inside a `focus::scroll_region`.
>
> Cancel and the question's link are held back only when they were last drawn wholly out of view, so a Cancel that is in
> view, even partly, still acts at once after a refusal (R-GYPW2, R-VMEW7). Escape and pointer presses are not affected.
> The session list scrolls its own rows (R-7XZJY), so a question on a session's row has the list's own check instead:
> there an answer acts while any of it is in view. Accepted difference (R-KJ5VF): the same question can be held to the
> stricter check on another surface.

`enforced_by`: PR 3's tests, and for rows the existing
`test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::enter_reveals_a_yolo_answer_after_the_listing_changed`
and
`test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::enter_reveals_a_yolo_answer_below_a_row_still_in_view`.

**R-VMEW7**, same file, PR 3. The guard on a Cancel wholly out of view exists today, although this rule says that Cancel
dismisses immediately. Summary, current text:

> - R-VMEW7: A focused answer keeps focus while busy unless moved; after a refusal, inline questions keep focus and
>   centered ones move it to Cancel (R-HJR7J); once settled, Escape or fresh Enter on Cancel dismisses immediately,
>   while non-Cancel answers wait until a frame showing the refusal is on screen before a fresh press retries or runs
>   them (detail).

New text:

> - R-VMEW7: A focused answer keeps focus while busy unless moved; after a refusal, inline questions keep focus and
>   centered ones move it to Cancel (R-HJR7J); once settled, Escape or fresh Enter on Cancel dismisses immediately,
>   while non-Cancel answers wait until a frame showing the refusal is on screen before a fresh press retries or runs
>   them. In an inline question, Enter or Space on an answer R-NEW holds back, Cancel included, first scrolls it into
>   view (detail).

Detail, second paragraph, current text (the first paragraph stays):

> Moving focus to Cancel prevents an accidental retry for a user who waited. Once the attempt has settled, Escape on the
> question or a fresh press on Cancel dismisses it immediately. Non-Cancel answers do nothing until a frame showing the
> refusal is on screen (shown, not merely drawn, as in R-TS3VJ and R-45WFZ), after which a fresh press on the refused
> answer retries (for example, when intervening input left focus there, R-53Q3V) or on another enabled answer, such as
> "Remove, don't ask again", runs that answer's action.

New text:

> Moving focus to Cancel prevents an accidental retry for a user who waited. Once the attempt has settled, Escape on the
> question or a fresh press on Cancel dismisses it immediately, except that Enter or Space on an inline question's
> Cancel that is wholly out of view first scrolls it into view (R-NEW). Non-Cancel answers do nothing until a frame
> showing the refusal is on screen (shown, not merely drawn, as in R-TS3VJ and R-45WFZ), after which a fresh press on
> the refused answer retries (for example, when intervening input left focus there, R-53Q3V) or on another enabled
> answer, such as "Remove, don't ask again", runs that answer's action. In an inline question, such a press first
> scrolls the answer into view if R-NEW holds it back, for example because the refusal pushed it down; a fresh press
> once that frame is on screen then runs it.

Add to its `enforced_by` PR 3's tests of the Cancel that stays in view after a refusal, the refused answer that is
revealed first and then retried, and the Cancel wholly out of view.

History for both, `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`, under "Decisions":

> - 2026-12-24 (R-NEW, R-VMEW7): the maintainer decided, by following the council's opinion on ignoring stray input,
>   that a key press answers an inline question only when the button is fully visible, judged after a pending scroll is
>   applied. Until then one visible pixel was enough. A question on a session's row keeps the list's own, weaker check
>   (the maintainer's answer to the planning question). That Cancel and the link keep the older check was the plan's
>   choice, approved with the wording. For keys on a Cancel wholly out of view this narrows "Cancel and Escape still act
>   at once" of 2026-12-22; Escape is unchanged. Source: triage outcome
>   `trailing-scrollable-question-drawn-bounds-clipping.md` and the planning answers for
>   `launcher-environments-explain`.

**R-W3WBW**, `CONTRACT/launch-agent-options.md`, PR 1. The summary stays. Detail, current text:

> The answer sets the host exactly as its settings would, then retries with the override. If changing the setting fails,
> the confirmation stays up with the reason.

New text:

> The answer sets the host exactly as its settings would, then retries with the override. If changing the setting fails,
> the confirmation stays up with the reason. If an edit has already taken the confirmation away, the launcher gives the
> reason instead (R-Y0FQK).

**R-Y0FQK**, same file, PR 1. The summary stays. Detail, current text:

> Before the host setting is written, the launcher writes nothing and gives the reason the launch cannot go ahead. Once
> the host has saved the setting, it says that the host now starts YOLO sessions without asking, beside any newer
> question or refusal, until the next edit or launch.

New text:

> Before the host setting is written, the launcher writes nothing and gives the reason the launch cannot go ahead. Once
> the host has saved the setting, it says that the host now starts YOLO sessions without asking, beside any newer
> question or refusal, until the next edit or launch. If saving the setting failed after an edit took the question away,
> the launcher gives that reason in the same place and for as long.

History for both, `spec-lore/HISTORY.md`, under "Harnesses and agent integration":

> - 2026-12-24 (R-W3WBW, R-Y0FQK): the maintainer decided that an action that fails is reported where the user acted,
>   and approved both rules' wording. When saving "don't ask again" fails after an edit took the YOLO question away, the
>   launcher now gives the reason. Until then only the host's row in Hosts showed it. Source: triage outcome
>   `trailing-failed-retired-yolo-write-silently-dropped.md` and the planning answers for
>   `launcher-environments-explain`.

**R-B6QNX**, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`, PR 4. "The last layer" fits neither a link display, which
keeps only the held key, nor the slash menu, which counts although it takes no focus. Summary, current text:

> - R-B6QNX: After Escape closes the last layer or cancels voice dictation, the interceptor swallows a second Escape
>   within 500 ms inclusive. A fresh Escape can still dismiss a layer that stayed open or opened in the meantime.

New text:

> - R-B6QNX: After Escape closes the last dialog or menu (a direct agent's slash menu included, a link display not) or
>   cancels voice dictation, the interceptor swallows a second Escape within 500 ms inclusive. A fresh Escape can still
>   dismiss a layer that stayed open or opened in the meantime.

Detail, first paragraph, current text (the second paragraph stays):

> When Escape cancels active dictation (including a pending microphone retry), arm the same guard as when it closes the
> last layer.

New text:

> When Escape cancels active dictation (including a pending microphone retry), arm the same guard as when it closes the
> last dialog or menu. A direct agent's slash menu counts as a menu although it takes no focus. After any other layer
> that takes no focus, such as a link display, only the held key is swallowed (R-6V6DF).

**R-2D97P**, `CONTRACT/launcher-flow.md`, PR 7. Summary, current text:

> - R-2D97P: New container shows Recipe and Container host (default: the last container host used while it is usable,
>   else the first usable one); unusable-Podman hosts are disabled with a reason, and a note says if the recipe builds
>   on first launch.

New text:

> - R-2D97P: New container shows Recipe and Container host (default: the last container host used while it is usable,
>   else the first usable one); unusable-Podman hosts are disabled with a reason, and a note gives the host's reason or
>   how the chosen recipe stands there, such as ready, building, built on first launch, a failed build, not offered,
>   unreadable or still being checked (detail).

Detail, current text:

> New container shows Recipe and Container host, defaulting to the last container host used while it is usable, else the
> first usable one. Hosts with unusable Podman are disabled with their reason, and the note says whether the recipe is
> ready there or builds on first launch.

New text:

> New container shows Recipe and Container host, defaulting to the last container host used while it is usable, else the
> first usable one. Hosts with unusable Podman are disabled with their reason, and the note says whether the recipe is
> ready there or builds on first launch. The host's own reason, if it has one, comes before anything else the note could
> say (R-CWJ7Q). Next comes a reason the recipe's status there carries, such as a failed build or an outdated prepared
> image (R-0YRVA, R-CNX5B); it takes the place of ready, building and builds on first launch. Without a status for the
> recipe there, the note says that the host doesn't offer the recipe, that the build status couldn't be read, or, only
> until the first answer arrives, that it is being checked. A status kept across a failed refresh still shows. While no
> recipe is chosen, the note gives at most the host's reason. There is no note about a container host that is no longer
> listed.

**R-Q7T27**, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, PR 9. Summary, current text:

> - R-Q7T27: Session Rename reads its context line from the current store row and draws it in the header's detail slot.

New text:

> - R-Q7T27: Session Rename reads its context line from the current store row, with the host's display name completed
>   from the host registry, and draws it in the header's detail slot.

Detail, current text:

> Beyond R-HT9A2: Session Rename reads its context line (agent, host, directory, status) from the current store row and
> draws it in the control header's detail slot.

New text:

> Beyond R-HT9A2: Session Rename reads its context line (agent, host, directory, status) from the current store row and
> draws it in the control header's detail slot. The registry says whether the host is the local one, which decides its
> display name (R-TNNA4, R-Y12FT).

**R-GKGJR**, same file, PR 9. Summary, current text:

> - R-GKGJR: The quick switcher draws host marks from the registry the store holds, while keeping its own session
>   listing.

New text:

> - R-GKGJR: The quick switcher takes host marks, and whether a host is the local one for the name it draws and
>   searches, from the registry the store holds, while keeping its own session listing.

Detail, current text:

> Beyond R-KBCWJ and R-SXMET: The quick switcher (`quick_switcher.rs`) draws each session's host mark from the host
> registry the GUI store holds as pushed, while keeping its own session listing (its one read per opening).

New text:

> Beyond R-KBCWJ and R-SXMET: The quick switcher (`quick_switcher.rs`) draws each session's host mark from the host
> registry the GUI store holds as pushed, while keeping its own session listing (its one read per opening). The same
> registry says whether a row's host is the local one, so the name it draws and matches is the display name (R-TNNA4).

### Concerns

- R-3BX7G (supervisor wire): no. Nothing sent or received changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. All new state is in memory.
- R-QMPWJ (running sessions): no. No running process is touched.
- R-C5698 (installer and updater layout): no.
- Does an older or newer component see a difference: no. Only the desktop app changes.
- Does it change what survives a restart, or what a running session needs after an update: no.
- Does it change the installer, the Mac bundle or the release site: no.
- Does it change the CLI agents are taught, or what an agent sees in its terminal: no. A focused terminal still gets
  every Escape while a layer that takes no focus is open (R-X7RG1). Holding Escape to close a direct agent's slash menu
  now does nothing more, as R-REG31 says.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action: no. PRs 3 and 5 make
  presses that bill, stop or delete wait longer. None becomes easier.
- Does it add a branch per harness or provider: no. The new container words go through the existing exhaustive match in
  the wording module.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim dfb118).
>
> ### What is done
>
> This plan settles thirteen review findings, nearly all about the session launcher: messages that were lost or named
> the wrong button, presses that acted on something you had not seen, and one computer shown under two names. In triage
> you decided to fix all of them.
>
> All of it is built, in nine draft pull requests: [#6591](https://github.com/scode/farhelm/pull/6591/changes),
> [#6592](https://github.com/scode/farhelm/pull/6592/changes),
> [#6593](https://github.com/scode/farhelm/pull/6593/changes),
> [#6594](https://github.com/scode/farhelm/pull/6594/changes),
> [#6595](https://github.com/scode/farhelm/pull/6595/changes),
> [#6596](https://github.com/scode/farhelm/pull/6596/changes),
> [#6597](https://github.com/scode/farhelm/pull/6597/changes),
> [#6598](https://github.com/scode/farhelm/pull/6598/changes) and
> [#6599](https://github.com/scode/farhelm/pull/6599/changes). The tests pass, and the code reviews and the
> spec-compliance review are finished. The delivery report is drafted.
>
> ### What is missing
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account. So nobody has done that review for these
> texts, all in the desktop app:
>
> - The note under a container recipe in the launcher, when the chosen host doesn't have the recipe:
>   `This recipe isn't available on <host>`. When Farhelm can't find out whether the recipe is built there:
>   `Couldn't load build status: <reason>`. Both are new.
> - Three messages that ask for another press now use the button's real name, one of Launch, Replace, Restart and "Stop
>   and restart". Here with Replace:
>   - "Couldn't verify that this is still the same host. Press Replace again to confirm."
>   - "Your session settings changed. Review them and press Replace again."
>   - "Recipe setup details are still updating. Press Replace again in a moment."
> - A message that used to show only inside the question asked before a YOLO launch can now also show beside the
>   launcher's main button:
>   `Not launched. Couldn't update YOLO settings for <host>: <reason>. Nothing was started, and <host> may still ask before YOLO launches.`
> - When you open "Restart with" for a session, its Host field now adds the host's state after the name: "(Suspended)"
>   or "(Stopped)".
> - "● Changed" now also shows beside an edited wrapper prefix and edited custom permission flags.
> - The closed Recipe field's hover help shows the recipe's whole label and, for a new sandbox, its size.
> - "Local (this machine)" replaces "this machine" in "Restart with", the lines "Restarting on ..." and "Replacing on
>   ...", Rename, the card of an unavailable session and the quick switcher.
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer.** The review
>    covers all nine pull requests, commits `a5d5e4d29..b8531981b`. Several earlier plans that stopped for the same
>    reason were settled this way, on the machine of the agent that lands the plans. The next agent to take this plan
>    applies the findings and delivers. This needs nothing from you as long as that machine is still signed in.
>    Otherwise it costs you one sign-in to Antigravity, on that machine or on the one this plan ran on.
> 2. **Accept the wording as it is above, as an exception to that rule for this plan only.** The next agent delivers
>    without the review, and the report says so. The risk is small: only the two texts under a container recipe are new
>    sentences. The others exist already and now show in more places or name the right button. All of them can be
>    reworded later.
>
> Recommendation: the first. If no machine is signed in and that can't change for a while, the second is reasonable,
> because none of these fixes reaches users while the plan waits. One of them matters for cost: today a press can wake a
> sleeping sandbox, which costs money, while the launcher still shows it as connected.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`a5d5e4d298..b8531981bc`, #6591 #6592 #6593 #6594 #6595 #6596 #6597 #6598 #6599). Its findings follow in full. The list
below says which to take. Keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- There are two findings. Take both. Neither changes what the app does, so applying them needs no second wording review.
- For the first one, keep the lead ("Not launched." or "Restart error.") on the notice that says the setting was saved,
  because that text does not say by itself that nothing started. Only the failed save loses it.
- For the second one, quote only the button name of several words. "Launch", "Replace" and "Restart" stay as they are.
- Update the tests, rule text and changelog fragments that repeat these sentences, if any do, and say in the report that
  the review ran at landing's request and what it changed.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/launcher/view.rs:3442-3449` and
   `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:532-542`
   (`Session launcher -> notices beside the main button`)
   - **Before**:
     `Not launched. Couldn't update YOLO settings for {host}: {reason}. Nothing was started, and {host} may still ask before YOLO launches.`
     (and
     `Restart error. Couldn't update YOLO settings for {host}: {reason}. Nothing was started, and {host} may still ask before YOLO launches.`
     in Restart with)
   - **After**:
     `Couldn't update YOLO settings for {host}: {reason}. Nothing was started, and {host} may still ask before YOLO launches.`
     (omit the prepended `{lead} ` for the failed-save alert in `yolo_setting_result`, keeping `{lead} ` only on the
     saved-setting notice whose body does not state that nothing started)
   - **Why**: Composed-string redundancy and surface accuracy — prepending `Not launched.` to `stop_asking_failed`
     repeats the same fact twice (`Not launched.` … `Nothing was started,`), and prepending `Restart error.` in Restart
     with mislabels a failed background host-setting save as a restart error; omitting the lead matches the inline YOLO
     question verbatim and preserves the full safety warning (`R-W3WBW` and `R-Y0FQK` do not quote the lead).

2. **Location**: `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:434-446`
   (`Session launcher -> Restart with -> notices beside the main button`)
   - **Before**:
     - `Couldn't verify that this is still the same host. Press Stop and restart again to confirm.`
     - `Your session settings changed. Review them and press Stop and restart again.`
   - **After**:
     - `Couldn't verify that this is still the same host. Press "Stop and restart" again to confirm.`
     - `Your session settings changed. Review them and press "Stop and restart" again.` (Keep single-word button names —
       `Launch`, `Replace`, `Restart` — unquoted, and quote multi-word button labels such as `"Stop and restart"`.)
   - **Why**: Composed-string hygiene — unquoted `press Stop and restart again` garden-paths into two separate actions
     (`press Stop` and `restart again`) with a redundant `restart again`; quoting the multi-word button label matches
     Farhelm's convention for multi-word control names in prose (neither `R-Y0FQK` nor `R-V600X` quotes these
     sentences).
