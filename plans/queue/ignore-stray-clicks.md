# Ignore clicks that belong to something else

## Goal

Three rare cases remain where a click does something the user didn't mean: a button fires from a press that began before
it became unavailable, on Linux a slow app takes the second half of a double-click for a new click, and an item in the
menu for several marked sessions slides under the pointer just before the menu closes. They can approve a request, close
a second terminal tab, or delete a session. After this plan, none of these clicks triggers the wrong action.

The maintainer asked for these fixes in triage, then on 2026-12-28: "I want to move straight into the to-do planning
flow to execute the decisions", and agreed to group these outcomes in one plan. Each outcome below is quoted from
`TRIAGE_OUTCOMES.md`; its Decision and Completion criteria are requirements. The planning notes are the planner's
proposals: keep to them unless the code shows a better way within the same criteria.

## Outline

Each fix extends the place that already decides about clicks. PR 1 clears a pending press in the vendored GPUI's element
painting, which every grouped button uses. PR 2 makes the vendored Wayland client count clicks by the events' own
timestamps. PR 3 makes the closing marked-session menu draw empty, as the row and host menus already do. Nothing new is
stored and no subsystem is added. The two vendored changes are patch layers of their own, stacked because they edit the
same lists in `vendor/README.md`; PR 3 is independent.

## PR 1: trailing-stale-press-after-disabled-release.md

Bookmark `plan/ignore-stray-clicks/01-interrupted-press`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: You press a button just as it becomes unavailable and let go. The button keeps the press, and if the very
  next mouse release lands on it after it works again, it fires. That can approve a request, stop a turn or close a
  shell. Confirmed for all grouped controls (approval answers, Add host, Stop turn, Skip in a form, Keep sessions
  running, refused confirmations, tab close, marked Restart/Replace). Checked on main (`18aa078e2`) by reading the code,
  not reproduced. A busy button drops its click listener, and `vendor/gpui/src/elements/div.rs` clears a pending press
  only while such a listener exists. Any release elsewhere clears it once the button works again. Bucket: `highest`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix code`. It follows their
  2026-12-24 ruling "Ignore stray input everywhere" (a press counts only for what it began on).
- Completion criteria: A press ends when its button becomes unavailable, for every button, preferably at the shared
  cause in the vendored GPUI (with its patch file, `vendor/README.md`) and not control by control. Tests cover an
  approval answer and a tab close: press, unavailable, release, available again, press elsewhere, release on the button.
- Execution: pending

### Planning notes: the code today

The assessment holds. Verified:

- `components/button.rs` passes no handler while busy or disabled, and `components/mod.rs::activate_on_click` then
  returns the element without `on_click`.
- `vendor/gpui/src/elements/div.rs::paint_mouse_listeners` installs the listeners that set, consume and clear
  `pending_mouse_down` only when the element has a click, auxiliary-click or drag listener.
- The state is kept by element id, so a press survives a busy frame in which the button is released. The next release
  over the re-enabled button takes the old press and fires. A release anywhere else clears it.
- The only other clear is in `request_layout`, for an active GPUI drag. The unconditional mouse-up listener resets
  `clicked_state` (the pressed look) only.

### Planning notes: the change

In `Interactivity::paint` (`div.rs`), after the style is computed and before the `Visibility::Hidden` early return:

```rust
if self.click_listeners.is_empty()
    && self.aux_click_listeners.is_empty()
    && self.drag_listener.is_none()
{
    // take element_state.pending_mouse_down, if any
}
```

- Put it in `paint`, not in an `else` in `paint_mouse_listeners`. An element that loses its listeners can also lose its
  hitbox (`should_insert_hitbox`), so that `else` might not run. No button in the app is ever hidden with
  `Visibility::Hidden`, so that case needs no handling.
- It also ends a press held through the whole unavailable interval, as "a press ends when its button becomes
  unavailable" asks.
- Every grouped control goes through the shared button, so none needs its own change.
- Side effect (inferred): the hover listener and tooltips read the same field. Today a stale press suppresses them on a
  busy button; after the fix, hover help can show there again.
- If a button goes unavailable and back without a frame drawn between, nothing changes. The user never saw it
  unavailable.

Ruled out:

- Fixing each control, or keying ids by a revision: nine places, and the next control would miss it.
- Keeping an inert click listener on busy buttons (`activate_on_click`): it clears a release during the busy frame, but
  a press held through the interval would still fire. It also makes a busy button look clickable to the driver record.
- Clearing `pending_keyboard_down` too: `activate_on_click` ignores GPUI's keyboard clicks, and the decision is about
  presses of the mouse.
- `elements/text.rs` has a similar `mouse_down_index` for clickable text. It is not a button and not in the finding.

Vendoring (`vendor/README.md`, "GPUI"). A change goes into the tree and a patch together. Add a layer, for example
`interrupted-press`, applied last: `vendor/patches/gpui/interrupted-press/gpui-0.3.0.patch`, covering `div.rs`, the new
test and its `[[test]]` entry in `vendor/gpui/Cargo.toml` (that manifest lists tests by hand). In the README add: the
layer table row, its paragraph (with "drop if upstream clears it"), the `git apply` line, the marker sentence near the
top of the GPUI section, and the test command. `div.rs` and `Cargo.toml` already carry the "Modified for Farhelm" line;
the new test file needs it. Add the test to `.agents/validation.md` and `.agents/run-all-tests.md`.

Size: about 10 lines of code, 100 to 130 of vendor test, 80 to 120 of app tests, 30 of docs, plus the patch file, which
repeats the vendored part.

### Tests

- New `vendor/gpui/tests/interrupted_press.rs`, shaped like `tests/accessibility_press.rs`: a button whose `on_click`
  can be dropped. (a) Press, drop, release, restore, press elsewhere, release on it: no click. (b) Press, drop, restore,
  release: no click. (c) A complete click afterwards works.
- `approvals/region_tests.rs`, beside `the_answers_pause_when_the_card_moves`: mouse down on an answer, `band(..)` moves
  the card, release, advance `ARM_DELAY`, press on empty space, release over the answer: no command. Then a full click
  answers. This covers the Allow path that matters most. Use `simulate_mouse_down`/`simulate_mouse_up`; the `click`
  helper is always a full click.
- `terminal/set/tests.rs`, beside `a_double_click_on_a_close_button_closes_one_tab`: with `skipping(..)` and t1 shown,
  mouse down on t1's ×, close t1 with `press_mac_cmd_w` (× busy), show a frame, release, `refuse_close(.., 500, ..)`,
  show a frame, press elsewhere, release on ×: no second DELETE. A full click then sends one.
- Existing held-press tests (`prompt_tests.rs::a_click_held_through_a_reword_answers_nothing_but_cancel`,
  `session_list/bulk_tests.rs::a_click_held_while_a_target_changes_stops_nothing`) should still pass (inferred). The
  first also expects a press held on Cancel to close the question, which stays true: Cancel is drawn busy only during an
  attempt.
- Reference images: none expected to change.

Changelog fragment: `fixed`.

## PR 2: trailing-wayland-double-close-delay.md

Bookmark `plan/ignore-stray-clicks/02-wayland-click-time`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: On Linux, if the app stalls between the clicks of a double-click, the second counts as a new click. It can
  close a second tab or answer a question that just appeared. Confirmed from the calculation; how often such stalls
  happen was not measured. Checked on main (`18aa078e2`) by reading the code, not reproduced.
  `vendor/gpui_platform_linux/src/linux/wayland/client.rs` measures the time between handling two presses, not the time
  the events carry. Farhelm's Linux build has no X11. Bucket: `highest`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix code`.
- Completion criteria: Count double-clicks by the events' own timestamps, with wrapping subtraction. A test covers a
  late second press and two slow, separate clicks. Update the vendored patch file (`vendor/README.md`).
- Execution: pending

### Planning notes: the code today

The assessment holds. Verified in `vendor/gpui_platform_linux/src/linux/wayland/client.rs`:

- The `wl_pointer::Event::Button` arm drops the event's `time` with `..`.
- It compares `state.click.last_click.elapsed()` with `DOUBLE_CLICK_INTERVAL` (400 ms, `linux/platform.rs`) and then
  sets `last_click = Instant::now()`. Both are handling times.
- That count feeds every double-click guard, including `Button::first_click_only` (tab ×) and question answers.

The error also runs the other way, which the assessment does not mention: two slow, separate clicks handled back to back
after a stall count as a double-click today, so the second is ignored. The criteria's second test covers this.

### Planning notes: the change

- `ClickState.last_click: Instant` becomes `last_press_time: u32`, the event's milliseconds.
- Move the count into a method, `ClickState::press(&mut self, button, location, time: u32) -> usize`, so it can be
  tested without a compositor. `DragState` in the same file is the precedent. It counts up when
  `time.wrapping_sub(last_press_time)` is under 400 and button and distance match, otherwise returns to 1.
- `last_mouse_button: None` already makes the first press count 1, so the initial time can be 0.
- The Button arm binds `time` and calls it. `Instant` stays imported for other uses.
- A timestamp slightly earlier than the last one wraps to a huge difference and counts as a new click.

Ruled out:

- `linux/x11/client.rs` has the same calculation, but Farhelm builds without X11. Leave it and say so in the README.
- Comparing both clocks: it would keep one of the two errors.
- Known limit (inferred): input that always carries the same timestamp, as a synthetic pointer might, would make nearby
  clicks look like double-clicks. The protocol requires a real time. A search of `scripts/`, `docs/` and `.agents/` for
  common Wayland pointer tools found none.

Vendoring: a second layer, for example `wayland-click-time`, with
`vendor/patches/gpui/wayland-click-time/gpui_platform_linux-0.3.0.patch`. Same README places as PR 1. `client.rs`
already carries the marker. The recorded Linux test command filters by name, so add the new tests' common name to it in
`vendor/README.md` and `.agents/validation.md`, and update `.agents/run-all-tests.md`.

Size: about 30 lines of code, 50 of tests, 20 of docs, plus the patch file.

### Tests

Unit tests in the `tests` module of `client.rs`, on `ClickState::press`:

- A second press 399 ms later by timestamp counts 2. Handling time is not an input, so this is the late second press.
- Two presses 400 ms or more apart count 1 each, however close together they are handled.
- A pair across the `u32` wrap counts 2. A different button, or a press more than 5 px away, counts 1.

That the event arm passes `time` has no test without a compositor; review covers it. The app's tests already cover what
a count of 2 does. No reference images. Changelog fragment: `fixed`, naming Linux.

## PR 3: trailing-marked-menu-shift-before-close.md

Bookmark `plan/ignore-stray-clicks/03-closing-marked-menu`, title type `fix`.

### Outcome as recorded

- Outcome: `fix spec+code`
- Assessment: The menu for several marked sessions sits at the bottom of the window and loses an item. For one frame it
  is drawn lower, so a click meant for Pin can hit Delete. Partly correct: running sessions and Replace now ask first
  unless confirmations are skipped, so what remains unasked by default is Delete of ended sessions without tabs. Press
  and release must both fall within that frame. Checked on main (`18aa078e2`) by reading the code
  (`session_list/marking.rs`), not reproduced. Bucket: `highest`, for Delete.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix spec+code`. Rule to change:
  R-2805S.
- Completion criteria: On the frame where the marked menu closes because its actions changed, no item can be chosen, as
  the single-session menu already does. Tests cover Delete (a session becoming unread) and Restart/Replace (a mute
  running out) in a menu at the window's bottom edge. R-2805S says so for the marked menu.
- Execution: pending

### Planning notes: the code today

The assessment holds. Verified:

- `session_list/marking.rs::marks_projected` runs while the list draws. When the actions change, or fewer than two marks
  remain for a right-press menu, it defers `layers::close_auto`.
- `MarkedMenu::render` then draws the new, shorter set in the same frame. A menu clamped to the window's bottom moves
  down by the lost item.
- `lifecycle_items`' handlers check only `captured.shown()`. The captured Delete or Restart/Replace value did not
  change, so the changed frame accepts it. Metadata items have no check at all.
- `RowMenu::unchanged` (`session_list/menu.rs`) does it right: it returns before adding items, so the closing frame is
  an empty panel. `HostMenu::unchanged` (`hosts/menu.rs`) does the same.
- The bar's ⋯ menu shares the code path. It has no Delete, but its items can shift too.

### Planning notes: the change

- Add `menu_closing: bool` to `marking::Kept`. `marks_projected` sets it where it defers the close.
  `open_marked_menu_on` clears it when a menu opens, after its early return for a menu that is already open: a refused
  opening during the closing frame must not bring the items back.
- `MarkedMenu::render` returns the empty scroll region when it is set, before calling `lifecycle_items`. The function
  already has that return for a missing list.
- This works because the list draws before the overlay on every frame and no view is cached, as `MarkedMenu`'s doc says.
- Keep the flag set until the next opening, not for one frame. If a second draw came before the deferred close, the
  projection would compare as unchanged and the items would return.
- Update the docs of `marks_projected`, `MarkedMenu` and `RowMenu::unchanged`.
- The press goes to the page behind the closing menu, as it already does for the row menu, so it can open a session row
  there. Tests assert that no Delete, Pin, Restart, Replace or Stop is sent, not that nothing is sent.

Ruled out:

- Copying `RowMenu`'s comparison of drawn items: it includes the text under each item, so the menu would close on
  changes R-2805S says leave it open (`a_changed_description_leaves_the_marked_menu_open`).
- Checking in each handler: seven or more places, including the environment items and submenus.
- Clearing the `ActionFrame`s: it guards the lifecycle items only, not Pin or Mute.

An open duration or group submenu is a separate layer that owns its items. It closes with its parent and its items do
not move (inferred), as with the row menu today. No change.

Not covered, by the rule's own text: a change only in the text under an item keeps the menu open and can still shift a
bottom-edge menu. A change in the attention list also closes the menu one frame late (`attention.rs`). The decision is
about changed actions only.

Size: about 15 lines of code, 130 to 170 of tests, 10 of spec.

### Tests

In `session_list/context_menu_tests.rs`, which has `mark`, `right_press`, `on_row` and `opens_at`. Follow
`menu_tests.rs::an_agent_ending_closes_its_menu_before_delete_takes_stops_place`: apply the change to the store,
`window.draw`, then `test_support::click_before_redraw`, all in one update. Use `with_real_text_system`, since places
depend on wrapping, and turn Skip session confirmations on (`snapshot(.., true)`), or a question would hide the bug.

- **Delete.** Three running, tabless sessions, `a` open. Mark `b` (read) and `c` (unread), using `.activity()` and
  `.seen()`. `b` becomes unread, so Mark unread goes. Press the upper part of the old Pin: no Delete, no pin, menu
  closed. Do not mark the open session; it marks itself read.
- **Restart/Replace.** Two pinned, ended, tabless sessions, one with `.muted(Some(deadline))`. The push drops the mute,
  so Unmute goes. Press the old Stop: no Restart, Replace or Stop is sent.
- Both assert the premises: the window is short enough that the menu ends at its bottom edge and not at the pointer, and
  reopening at the same point puts Delete (or Restart/Replace) where the press was. Call `show_next_frame` before the
  change, or the `shown()` check hides the bug.
- Keep `the_marked_menu_closes_when_its_offers_change` and `a_changed_description_leaves_the_marked_menu_open` as they
  are.

No reference images change; the empty frame is never a captured state. Changelog fragment: `fixed`.

## How to run this plan

**The checkout.** This goal runs in the checkout the executing session runs in: the nearest Git or jj working tree
containing the session's working directory. First confirm that one of its remotes is the GitHub repository
`scode/farhelm`. If not, stop before the resume protocol, write nothing, and say that the plan has to be started from a
checkout of that project. Every path here is relative to the checkout's root. Read the state of `main`, bookmarks and
PRs when you start; nothing here records it.

**Governing files.** Follow `plans/AGENTS.md` (the executor's reading list) and `plans/.agents/executing.md`, "Executing
one plan". Execute each outcome per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".
Where this plan and those files differ on procedure, those files win.

**Working log and resuming.** The log is this plan's record, `plan/ignore-stray-clicks`: after claiming the plan, run
`cargo xtask records path plan/ignore-stray-clicks` and use `log.md` in the directory it prints
(`plans/.agents/outside-files.md`). Run the `agent-resumeable` skill on that file's absolute path right after the
checkout check. If the log exists, read all of it, compare it with the open PRs and version control, and continue from
there. If it doesn't, this is a fresh start. Never keep a log beside the checkout.

**Execution mode: no-workhorse.** The maintainer's planning rules choose this mode explicitly. Give no unit of your own
work to a weaker model or a lower effort than your own. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`; if galaxy-brain is active, this file is the instruction to stop it. Sub-agents at your own model
and effort are fine where they save time without costing quality, in worktrees or jj workspaces of their own if they
could conflict. You own the stack and every PR. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires",
lists (the spec-compliance review among them) and the review gate are exempt from this paragraph and keep the model and
effort their rules name. Use `scode-harness-shellout` for a model you can't launch natively.

**Resource watchdog.** Mandatory, right after the resume protocol and before the first delegation. Use the script
`scripts/watchdog` of the installed `scode-build-goal` skill, its path resolved with `realpath`, and follow "Resource
watchdog" in that skill's `SKILL.md` for how your harness runs, verifies, restarts and falls back from it. The status
file is `farhelm-plan-ignore-stray-clicks-watchdog.json` in the parent directory of the executing checkout, never in the
record's directory. Watch the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch
directory and any build directory on another filesystem, every 60 seconds at the script's default alert levels. Prove an
alert, a sampler exit and a stale heartbeat on throwaway status files before relying on it. Run `watchdog check` before
each new workload and at natural boundaries. On a shortage, stop launching work, delete worktrees and build output this
run owns, and carry on only once `check` passes. While monitoring is broken, launch nothing new until it is restored.
Log the handles, and stop the monitors when the plan closes.

**Stack and PRs.** Use the `jjstack` skill. One PR per outcome, in the order this plan gives, on `main@origin`, or on
this plan's own open PRs when resuming, never on another plan's. Bookmarks are
`plan/ignore-stray-clicks/<nn>-<short-name>`. PRs stay drafts; never mark one ready and never merge. Don't rebase onto
`main@origin` during the run. Fix a PR of this stack in its own commit, not with a correction on top. Commit messages,
changelog fragments and validation follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and
validation") and `.agents/validation.md`. Each PR also removes its feedback file and index entry and moves its ledger
entry to the archive, as `execute-outcomes.md` says. Never edit `plans/`, `website/src/content/docs/` or
`scripts/docs-shots/`.

**Reading the rules.** Before editing a PR's code, run `scripts/spec-for` on the paths it will touch and read its
must-read list in full. The planning notes above come from reading the code; nothing was built, run or reproduced for
them. Sizes are estimates, not targets. Line numbers are approximate. Check each claim against the code before relying
on it.

**Review gate.** Before a PR is finished, have it reviewed by `opus` at high effort, launched with fresh context. Give
it the checkout's root, the commit range, this plan's path, the outcome's text, and a findings file in your scratch
directory. A PR that changes tests or fixtures also supplies the full text of `.agents/test-authoring.md`. Its charter:
"Review this PR for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the plan's
completion criteria), design (whether the change fits the codebase and the goal, and whether a simpler shape would do)
and idiomatic code. Write findings to the named file, most severe first, each with the file, the quoted code, what is
wrong and the smallest fix. Edit nothing and touch no version-control state." Resolve what it finds before moving on.

**Scope reassessment.** Before a substantial departure from the outline (a new mechanism, a second copy of an existing
one, a generalization nobody asked for), and before a third round of repairs to one component, have a fresh-context
sub-agent at your own model and effort review it. Give it the outcomes, this plan, the current diff, and the departure
with the simpler alternative you ruled out. Its charter: "Identify where this does more than the user needs, and where
it duplicates a mechanism the repository already has. For each substantial new mechanism, say which requirement makes it
necessary and whether an existing facility or narrower supported behavior would do. Where it does the same job as an
existing mechanism, say whether that one could be reused as it stands or generalized for the uses in hand, or whether
separate is better because sharing would blur two contracts. Propose the smallest coherent design. Mark any
simplification that would change an explicit requirement, and any close call. Don't manufacture objections or add
safeguards or abstraction to justify the design. Write findings to the named file; change nothing else." A reuse choice
within the agreed scope is then yours: decide it and log it.

**Decisions and questions.** Log each consequential choice in the working log as `DECISION`, with the alternatives.
Never ask the maintainer anything in conversation: no question, optional or not, no offer of more work, no harness
question or approval prompt. A fork within the agreed scope is decided and logged. A change of scope, a weakened
guarantee, a dropped completion criterion, or a rule change that needs the maintainer and that "Spec compliance" below
doesn't approve is a block, per `plans/.agents/executing.md`, "Executing one plan", step 10. Finish independent work
before blocking. Things worth knowing and possible follow-ups go into the report as statements.

**Finishing.** When every PR has passed its gate, do step 11 of `plans/.agents/executing.md`: one spec-compliance review
of the whole stack, then one user-facing text review if in-app words changed, then the report. Goal reached: a linear
stack of open draft PRs, one per outcome, that together meet every completion criterion and have each passed the review
gate, with the latest `## Decisions` entry, if any, satisfied. Delivering the report is the executor's closing step.

## Spec compliance

Each rule edit listed here is a step of the PR it is listed under, in the PR whose code makes the old text false. The
whole stack gets one spec-compliance review before delivery (`plans/.agents/executing.md`, "Executing one plan", step
11); `.agents/spec-compliance-review.md`, "Repeating a review", decides about further passes. A rule change not listed
here is a block if it needs the maintainer.

Edits marked **Confirmed** were approved by the maintainer on the planning page on 2026-12-28. The text shown there is
reproduced word for word; a summary line, test reference or comment edit listed with it only follows from it. Unmarked
edits follow directly from the outcome's recorded decision.

### PR 1: trailing-stale-press-after-disabled-release.md

No existing rule text must change, but no rule states the promise this PR makes. Add one beside R-CEG08 in
`crates/gui/farhelm-gui/src/components/CONTRACT.md`, with an ID minted the usual way. It records behavior the outcome
already approved.

- Summary: "A mouse press on a control ends when a frame draws the control unavailable or busy: no later release clicks
  it, even once it is available again."
- Detail: "The next click needs a fresh press. The vendored GPUI drops the press when an element is painted without a
  click, auxiliary-click or drag listener, which is how `components::activate_on_click` draws an unavailable control. A
  control that goes unavailable and back with no frame drawn between keeps its press."
- `enforced_by`: the new vendor test and both new app tests.

In `vendor/CONTRACT.md`, add "R-6DGH0" and "R-Z8SP5" to `implements_rules`: after this PR vendored code decides whether
they hold.

Must stay true:

- R-G9KB0 (`CONTRACT/helm-connection.md`): a pointer action uses the target, consent and preconditions of the frame the
  user was shown.
- R-6DGH0 (`CONTRACT/agent-cli-approvals.md`): the 700 ms answer pause. Approval consent.
- R-4VRJV (`approvals/INTERNALS.md`): the pause follows every change.
- R-45WFZ and R-VMEW7 (`prompt/CONTRACT.md`): an answer waits for the shown frame; "A retry takes a fresh press on the
  answer." Consent to destroy. Today's bug breaks that sentence.
- R-Z8SP5 (`CONTRACT/terminal-tabs.md`): "A double-click on it closes at most the tab it began on." Ends a shell.
- R-GMSQZ (`vendor/INTERNALS.md`): vendored with patch files.

Add the approval test to `enforced_by` of R-6DGH0. The tab test belongs to the new rule only: it checks nothing R-Z8SP5
says.

### PR 2: trailing-wayland-double-close-delay.md

No rule text must change. Add "R-6V6DF" to `implements_rules` in `vendor/CONTRACT.md`, and the late-second-press unit
test to R-6V6DF's `enforced_by`. Must stay true:

- R-6V6DF (`CONTRACT/keyboard-focus.md`): later clicks of a double-click answer, close, cancel or discard nothing more,
  and a fresh click is ordinary input. This covers R-N40W8, R-YC4WY, R-3J7J9, R-XWERQ, R-GJ3JZ and R-EDBS2, which rely
  on the same count. R-M5XPE: only the first click of a double-click transfers a file. R-DVRZ1: only the first opens a
  link.
- R-Z8SP5 ("Separate clicks close tab after tab"; a double-click closes one), R-45WFZ (the second click of a
  double-click answers nothing) and R-6DGH0. They concern ending a shell, consent to destroy and approvals. R-GMSQZ
  applies.

### PR 3: trailing-marked-menu-shift-before-close.md

**R-2805S** (`CONTRACT/keyboard-focus.md`) changes. It concerns consent to destroy: the unasked action is Delete.

**Confirmed (planning page, 2026-12-28).** Summary line: keep the current text and append this sentence at its end,
after "(Settings unsaved-changes and configuration import exceptions in detail).":

"A press on a session, group, marked-session or host menu that is closing because its items or offered actions changed,
or because too few marked sessions remain, chooses none of its items."

Detail, current: "The marked-session menu closes when the actions it offers change or, when a right press or Shift+F10
opened it, when fewer than two marked sessions are shown. Otherwise, a change only in the text under an item or in the
marked count leaves it open. A change in the attention list closes the sidebar's menus below it (R-M37S7)."

Proposed: "The marked-session menu closes when the actions it offers change or, when a right press or Shift+F10 opened
it, when fewer than two marked sessions are shown. **A press on the changed menu, before it has closed for either
reason, chooses none of its items: at the bottom of the window the remaining items move down, and a click meant for Pin
could otherwise land on Delete.** Otherwise, a change only in the text under an item or in the marked count leaves it
open. A change in the attention list closes the sidebar's menus below it (R-M37S7)."

"Either reason" also covers the close when fewer than two marked sessions remain, which the outcome doesn't name. The
same flag serves both.

Add both new tests to its `enforced_by`, and this entry to `spec-lore/HISTORY.md`, beside the 2026-12-24 R-2805S
entries:

- 2026-12-28 (R-2805S): the maintainer decided that a press on the marked-session menu chooses nothing once its actions
  have changed, or too few marks remain, and it is closing. Until then the menu drew its new items for one frame, and at
  the bottom of the window Delete could move under a click meant for Pin. Source: triage outcome
  `trailing-marked-menu-shift-before-close.md`, plan `ignore-stray-clicks`.

Must stay true, unchanged: R-G9KB0 (input acts on the frame shown), R-3VDST (what the combined menu holds), R-7W585
(guarded return after an automatic close), R-DK175 (where focus returns), R-9B0KF (a submenu closes with its parent).
R-5NHH8 accepts sub-second early input in general; R-2805S is the narrower promise, as it already is for the row menu.

`plans/queue/prompt-setting-help.md` adds an exception to the same summary line, which it quotes as an excerpt.
Appending a sentence leaves that excerpt intact.

### Concerns

R-3BX7G, R-6D400, R-RDJKN, R-ZM4W8, R-QMPWJ, R-C5698: no; nothing crosses the wire, is stored, or reaches a running
session. Destructive action: yes, all three make unintended approvals and deletions rarer
(`CONTRACT/destructive-consent.md`, `CONTRACT/agent-cli-approvals.md`); none adds one. No CLI, agent-visible terminal,
outbound connection or per-harness or per-provider branch changes. Short UI operations: no new operation.

## Release note

No release note needed.
