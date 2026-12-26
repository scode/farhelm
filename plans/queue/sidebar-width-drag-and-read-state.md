# Narrow-window sidebar, steady open-session read state, narrow click guards, steady Shift-drag header

NOTE: These are instructions for an unattended run that builds the work as a stack of draft PRs. The module spec tree
stays authoritative over anything said here, except where this file carries a spec edit as an explicit step (see "Spec
compliance"). A later `## Decisions` entry in this file wins over anything in the body it contradicts.

## The goal

Four small follow-ups in the Farhelm desktop app, one PR each:

1. In a window too narrow for the saved sidebar width, the sidebar shows narrower, so the whole session pane fits. The
   saved width comes back when there is room.
2. New output on the open session no longer flips it to unread for a moment, so its menu stays open and its dot and
   status line stay steady while Farhelm records the output as read.
3. Clicks in host menus, host action prompts, session menus and the buttons at the top of an open session are no longer
   dropped because something unrelated changed in the background.
4. During a Shift-drag over the session list, the list's heading keeps its height, so rows do not move under the pointer
   because of the marking itself.

### Acceptance criteria

- **Narrow window:** with 656 px saved and a 720 px window, the sidebar shows 398 px beside a 322 px pane, and nothing
  is clipped. Widening the window shows 656 px again without a write. Dragging and stepping start from the narrowed
  width, and trying to widen at the limit never replaces a wider saved width. Sideways scrolling starts only below 616
  px. The permission-button visibility check still works there.
- **Open session:** while an automatic read mark is unanswered, the row, open menu, details bar, stale band, group mark,
  quick switcher and bulk question all show the open session as read. A refusal returns all of them to unread. A manual
  Mark unread turns the session unread exactly once, and it stays unread until the user leaves and returns or new output
  arrives.
- **Clicks:** background changes to ignored fields never drop a press. A change to what the control targets, says,
  offers, asks or causes still does, until a newly drawn frame has been shown.
- **Shift-drag:** no row moves because of marking during a sweep. Release shows the full marked bar over exactly the
  range last highlighted, and the bar's controls do nothing before that. The old anti-flicker workaround and its
  accepted gap are gone.
- Every spec edit under "Spec compliance", "Must change", is in the PR it is listed for.
- The four covered `TODO.md` entries and the review-queue item PR 1 fixes are gone.

## Where requirements come from

Keep these sources apart. A reviewer may challenge the planner's choices against the first three. Nobody but the
maintainer may weaken those.

### 1. The maintainer's request, verbatim

These are the four `TODO.md` entries this plan covers, all from the "Plan follow-ups" bucket.

**Sidebar width (PR 1)**

- **Temporarily narrow the displayed sidebar in narrow windows so the whole session pane fits.** When the window is too
  narrow for the saved sidebar width plus the 320 px session pane, clamp the displayed sidebar width down to its 296 px
  minimum so terminals, chat views, question forms, and permission requests fit inside the window without silent
  horizontal clipping; restore the saved sidebar width automatically when room returns, and start divider dragging and
  keyboard resizing from the displayed width. Keep the existing permission-button visibility check as a backstop, and
  leave the planned Immediate work sharing the 0.4-second lockout pause and redraw guard between permission buttons and
  question forms unchanged. Updates the horizontal-scrolling rule in `CONTRACT/desktop-chrome-and-ui.md` and addresses
  `review_feedback_queue/wide-sidebar-hides-terminal.md`. From plan `chat-answers-match-the-screen`.

**Open session read state (PR 2)**

- **Keep the currently open session read on screen while Farhelm records its new output.** Treat new output on the
  currently open session as read locally as soon as the automatic read mark is dispatched (synchronously on the store
  push before redraw) until the helm confirms or refuses it, so the open session never briefly flips to unread and its
  sidebar menu stays open alongside a steady unread dot and header status line. Keep the helm authoritative if recording
  fails, and keep an explicit **Mark unread** sticking until the user leaves and returns or new output arrives. From
  plan `menus-act-on-what-you-chose`.

**Click guards (PR 3)**

- **Narrow menu and header safety checks so unrelated background updates do not silently drop clicks.** Across host
  menus, host action prompts, session menus, and the buttons at the top of an open session, narrow the press-safety
  comparison from the entire host or session state to the fields that affect the control's target, wording,
  availability, confirmation, or consequences so background updates (such as connection-attempt counts or session
  activity updates) stop silently dropping clicks. From plan `containers-leave-nothing-behind`.

**Shift-drag heading (PR 4)**

- **Hold the sidebar header height steady during a Shift-drag.** Keep the header area above the session list at its
  pre-drag height throughout a Shift-drag so adding sandbox or container buttons does not wrap the bar and push rows
  downward under the pointer: if no sessions were marked beforehand, show only the live marked count in the sidebar
  heading's existing height; if sessions were already marked, keep the visible bar as drawn and update only its count so
  it neither grows nor shrinks mid-drag. Show the full wrapping marked-sessions action bar only after releasing the
  mouse button, keep the exact selection last highlighted on screen, keep updating the highlighted range on scroll or
  list changes, and retire the anti-flicker freeze workaround and its accepted gap. From plan
  `bulk-actions-cover-what-you-see`.

### 2. Decisions the maintainer already made

Do not silently reverse any of these.

- **Defaults accepted as proposed:**
  - In a narrow window, dragging or stepping the sidebar stops at the widest that window can show with the host rail
    collapsed, so no wider, invisible width is saved.
  - Every place that shows a session's status follows the temporary read state, not only the three the request names, so
    they never disagree. That includes the notice for an unreachable host, collapsed groups and bulk questions.
  - Mark unread pressed while Farhelm is still recording new output as read shows once, when the helm applies it,
    instead of flickering between unread and read.
  - The Remove host question reads the host's current connection state and build when it opens, so a connection change
    no longer drops the click.
  - Re-run and Remove still ignore a click when the installation behind the host changed since the menu was drawn. This
    can drop one click when a new host is first contacted.
  - The dialog shown after a host refuses an action is left unchanged, because it keeps the host it opened with, so a
    background update cannot drop its press.
  - Only the session list's own heading is held during a Shift-drag. Host alerts and notices above the rows can still
    appear and move them.
  - The held heading is the one on screen when the drag starts moving, not when the button goes down.
  - The plan does not wait for the bulk Delete warnings plan (see "Dependencies").
- **Spec updates are authorized.** The maintainer authorized all spec updates that follow from this plan, which covers
  every edit under "Must change". Any other rule change that needs the maintainer is still a block.
- **Execution mode:** no-workhorse, chosen explicitly.
- **Review gate:** one fresh-context `opus` agent at `high` effort.
- **Release note:** none.
- **Mockup:** none. There is no new panel, control or wording.

### 3. Binding repository constraints

- `AGENTS.md`: "Code rules" (no per-harness or per-provider branches in shared code), "Conventional Commits", "Changelog
  fragments", "Tests and validation", "Frozen material", "The live install is off-limits", "Sharing the machine with
  other agents" and "Agent scratch space".
- `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md` and
  `.agents/spec-compliance-review.md`.
- `.agents/test-authoring.md` and `.agents/validation.md` for every test, and `review_feedback_queue/AGENTS.md` for the
  queue item.
- The rules under "Spec compliance", "Must honor".

### 4. Choices the planner proposed

Everything under "Implementation outline" and "The PR stack" that the sections above do not state is the planner's. You
may simplify such a choice when the request, the decisions and the constraints still hold (log it as DECISION).

## Implementation outline

This is GUI work in one crate. There is no protocol, database, installer or cross-process change, and no new persistent
state. Overall complexity is medium. The risk is in GUI timing (what a frame showed, what is in flight) and in layout
tests that need real text. In every PR the existing mechanism is extended rather than copied:

- **PR 1** generalizes `sidebar::shown_width`, which already gives up the expanded rail's extra pixels in a narrow
  window. There is no second clamping helper.
- **PR 2** adds one small UI-session global, `PendingSeen`, built like the one in `session_list/delete_notice.rs`. It is
  needed because the store may only hold what the helm pushed (`R-H800G`), so the cover cannot live there.
- **PR 3** adds one method to `ActionFrame`, `capture_with`, and three borrowed comparison predicates. There are no key
  structs, no per-frame key cloning and no `PartialEq` that hides ignored fields.
- **PR 4** draws the existing marked bar from a frozen clone of the existing `marking::Projection`, rather than keeping
  a second list of bar controls. It removes more drag state than it adds.

At planning time none of the four was on `main`. Check that before starting. If part of one has landed since, build only
what is missing and log it. Line numbers are left out on purpose: find the places named here by content.

### Dependencies

None. Two plans were in flight when this was written and touch some of the same files, without supplying anything this
plan needs:

- `bulk-delete-fixed-warnings` also edits `session_list/bulk.rs` and `prompt.rs`. The overlap is textual.
- `keep-typed-messages` may touch `direct_agent/tests.rs`, where PR 1 changes two test window sizes.

The landing monitor resolves those overlaps. Do not rebase for them.

## The PR stack

A linear stack in this order. Below, `G/` means `crates/gui/farhelm-gui/src/`. Each PR carries its code, tests, comment
updates, spec edits, `enforced_by` lists and history entries together, plus its changelog fragment.

### PR 1: `plan/sidebar-width-drag-and-read-state/01-narrow-sidebar-clamping`

Suggested title: `fix(gui): clamp displayed sidebar width in narrow windows`

1. Generalize `sidebar::shown_width(width, expanded, viewport)`, keeping its existing `room` calculation: the target is
   `width`, plus `expansion::EXTRA` when expanded, and the result is `target.min(room).max(296)`. The stored preference
   is untouched, so a wider window shows it again. At 720 px `room` is 398, so the 396 px default does not change.
2. For drag start, stepping and the divider's `aria-valuenow`, use `shown_width(width, false, viewport)`, called the
   **narrowed width** below. It equals the displayed width while the rail is collapsed, and leaves out the rail's extra
   width while it is expanded (`R-629FX`). `Sidebar::drag` and `Sidebar::step` need the viewport passed in.
3. Cap drag and step targets at `room.max(296)`, and never above 656. In a roomy window this changes nothing.
4. Write nothing when the target equals the narrowed width and the stored or held width is wider. This covers Right at
   the ceiling, dragging right at the ceiling, and dragging left and back within one gesture. All other steps still
   write, including Right at a stored 656 in a roomy window, which
   `the_arrows_step_clamp_write_each_press_and_keep_focus` pins. Double-click still resets to 396.
5. Leave `main_view::reveal_main_pane` and the permission-button visibility check alone. They remain the backstop below
   616 px. Do not touch the shared 0.4-second pause work.
6. Update the comments this makes false, citing rule IDs instead of restating rules. In `G/sidebar.rs`: the module docs,
   the `R-3WZ1J` quotation on `MAIN_PANE_MIN_WIDTH`, and the docs of `shown_width`. In `G/sidebar/tests.rs`: the
   docstrings of `a_window_too_narrow_for_both_panes_scrolls_sideways` and
   `the_main_pane_keeps_its_floor_at_the_minimum_window_with_the_widest_sidebar`, which quote the old rule and describe
   a 656 px sidebar at 720 px.
7. Add `"R-WTXW1"` to `implements_rules` in `crates/gui/farhelm-gui/CONTRACT.md`. The module owns `sidebar.rs`, whose
   test enforces that rule.
8. Remove `review_feedback_queue/wide-sidebar-hides-terminal.md` and its entry in `review_feedback_queue/INDEX.md`.

NOTE: This PR does not fix the neighboring queue item `review_feedback_queue/sidebar-drag-dead-when-rail-expanded.md`.
With the rail expanded in a narrow window, a drag still changes the saved width before the visible edge moves. Leave
that item open. If this PR makes part of it false (its description of `shown_width`, say), narrow the file to what
remains, per `review_feedback_queue/AGENTS.md`.

Tests:

- `G/sidebar/tests.rs`: change the 720 px cases to expect 398 px beside a 322 px pane. Move horizontal-scroll coverage
  to a window under 616 px (560 px, for example). Add these cases:
  - widening the window restores the saved width;
  - drag and step start from the displayed width;
  - Right, drag-right and left-and-back at the ceiling each keep a saved 656 and send no write;
  - a target below the ceiling writes.
- `G/session_list/host_rail/expansion/tests.rs`: update the collapsed 500 px and 656-at-720 px expectations. Add an
  expanded rail in a narrow window: at 800 px with 396 saved the sidebar shows 478, the divider reports 396, Left saves
  386, and a drag saves a width measured from 396. Keep `the_divider_sits_at_the_shown_edge_and_drags_the_stored_width`
  for the roomy case. `the_sidebar_widens_by_164_pixels_down_to_the_main_panes_floor` is cited by both `R-WDYX3` and
  `R-JNBM8`, so a rename changes both citations.
- `G/desktop/tests.rs`: `in_a_narrow_window_the_app_bar_runs_above_both_panes` moves to 617 px, where the header still
  floats. Nothing scrolls sideways at 617 px, because 296 + 320 fits. The 560 px case covers scrolling.
- `G/direct_agent/tests.rs`: `a_key_scrolls_to_an_answer_outside_the_window_before_giving_it` and
  `a_click_on_the_visible_strip_of_an_answer_gives_nothing` open a 720 px window and rely on a 656 px sidebar cutting
  the pane off. Clamping removes that premise. Open them at about 360 px (296 plus the same 64 px strip) and update
  their coordinates, so they still prove the backstop.
- Check the other tests that combine a wide saved sidebar with a narrow window.

### PR 2: `plan/sidebar-width-drag-and-read-state/02-optimistic-open-session-read`

Suggested title: `fix(gui): keep open session read while automatic read mark records`

1. In `G/session_list/seen.rs` add `PendingSeen`: a `Global` holding `PerSession` state (`next_seq` and a map from
   session key to `(seq, activity)`), with `observe` built on `observe_global`, following
   `G/session_list/delete_notice.rs`. An entry in it is called a **cover** below. `SessionList` and `SessionPane`
   observe it. It never touches `HelmStore`, and a UI-session reset drops it. `SessionList`'s observer also calls
   `reconcile_bulk_question`, because a redraw alone does not reword an open bulk question when a cover ends without a
   store change.
2. Record a cover only for a `selection::seen_due` mark. `selection::mark_seen` also serves `leave_due`, which must
   record none, so separate the two paths. The order is:
   1. Build the `ApiPath`. On an error, log and stop.
   2. Allocate the sequence number and call `operations::send`.
   3. Record the cover only if `send` returned `true`. It returns `false`, and never calls back, when there is no active
      UI session. The callback is deferred, so recording after `send` still precedes both the reply and the redraw.
3. On the reply, remove the cover only if its sequence number still matches. On an error, log it (`R-M47XV`). Observers
   then redraw from the helm's record. The helm pushes the new record before replying, so success does not flicker.
4. A cover ends only on the reply to its own mark or on a UI-session reset. A manual Mark unread does **not** clear it.
   Seen writes share the ordered lane, so the helm applies the automatic mark first and pushes that; clearing the cover
   at the press would turn the row unread, read and unread again. With the cover kept, the row turns unread once: when
   the helm applies the Mark unread, or at the reply if the automatic mark is refused. Manual toggles never apply ahead
   of the store. State this reason in a comment on `PendingSeen`.
5. Keep the helper surface small:
   - `status.rs`: private `past_seen_mark_with`, `pub(super) unseen_with`, `pub(crate) live_with`, and the `cx`-reading
     wrappers `live_for`, `badge_for` and `row_badge_for`.
   - `seen.rs`: `offered_for`.
   - No `unseen_for`, since nothing would call it. No new `badge_with`, since `status.rs` already has a private function
     of that name.
   - `seen_due`, `leave_due` and the lifecycle guards keep reading the raw helm state.
6. Wire every live status surface. In `G/session_list/`: `row.rs`, `menu.rs`, `groups.rs`, `summary.rs`, `rename.rs`,
   `marking.rs`, `bulk.rs`, `bulk_environment.rs`, `quick_switcher.rs` and `seen::dot`. In the pane: `session_pane.rs`,
   `session_pane/details.rs` and `session_pane/unavailable.rs` (`Band::of`, the stale session's status band). Pure
   functions such as `Details::of`, `Band::of` and `marking::project` take the local value as an argument, so goldens
   and unit tests stay free of `cx`. `mute.rs` needs nothing, because a muted row never reads unseen.
   - In the bulk files the value must reach every place a target's status is frozen or rebuilt: `Target::with` (through
     `Target::of`, `starting`, `frozen_as` and `refrozen`), `reconciled`, and `Row::capture` with the environment
     question's re-read. Otherwise covered output rewords an open question for nothing.
   - `SessionList::settle` runs `reconcile_bulk_question` before it sends the mark. That order can stay: the reword is
     deferred and compares again when it runs, by which time the cover is recorded.
7. Update the comments this makes false:
   - in `G/session_list/menu.rs`, the comment on the Mark read or Mark unread item, which says the open session's own
     new output reads unread until its automatic mark comes back and can close its menu;
   - "Nothing is shown in advance" in the `seen.rs` module docs, now limited to manual toggles;
   - the `status.rs` module docs and the docs of `status::live` ("Every surface that draws a session's status asks
     here");
   - the `G/session_pane/details.rs` module docs, which name `status::live`;
   - in `quick_switcher.rs`, note that its rows come from its own read of the list, so a row read before the mark landed
     can turn unread when the cover ends.

Tests (`G/session_list/seen_tests.rs`, `G/session_list/bulk_tests.rs`, `G/session_pane/details_tests.rs`, and the
unavailable-pane tests):

- With the write unanswered, new output on the open session leaves its menu open and its dot and details bar steady.
- Opening an unread session shows it as read before the helm replies.
- A refusal returns every surface to unread and closes the open menu.
- A stale open session keeps its row, menu and stale band in agreement while in flight and after a refusal.
- An older reply does not clear a newer cover.
- A mark that was not dispatched, and a leave refresh, each leave no cover.
- Mark unread pressed while an automatic mark is in flight turns the session unread once and it stays unread, both when
  the automatic mark succeeds and when it is refused. The row never goes unread, read, unread. Cite this under `R-91S3P`
  and `R-G6GBH`.
- With a bulk question open on the open session, covered new output does not reword it. A refused automatic mark rewords
  its status, sends nothing, and holds the answer until the new words are shown. Cite this under `R-G7ACS`.
- A UI-session reset drops covers.

### PR 3: `plan/sidebar-width-drag-and-read-state/03-narrow-press-safety-checks`

Suggested title: `fix(gui): narrow menu and header press-safety comparisons`

1. In `G/prompt.rs` add
   `ActionFrame::capture_with(data, offer, same: impl FnOnce(&T, &T) -> bool, window) -> ShownAction<T>`. `capture`
   delegates to it with `PartialEq::eq`. Move `current` and `clear` to the impl without the `T: PartialEq` bound. Every
   `ActionFrame` type stays as it is.
2. Add three borrowed predicates. Each destructures its types exhaustively, with no `..`, so a new field fails to
   compile until someone classifies it:
   - `Actionable::same_presented` in `G/session_list/menu.rs`, used by the row menu, `Header`, `CaretMenu`,
     `outcome::recovery` and `unavailable::resume_button`.
   - `same_rerun_target` and `same_remove_target` in `G/hosts/menu.rs`.
3. Fields that must match:
   - **Session actions:** store, key, `skips_questions`, `environment`, `stop`, `environment_delete`; from the row,
     `host`, `host_identity`, `host_name`, `stale`; from its info, `id`, `title`, `cwd`, `canonical_cwd`,
     `working_copy`, `launch`, `invocation`, `agent_kind`, `persistent_hook_setup`, `github_repo`, the whole `status`
     (including a direct agent's failed run and ended flag), `unknown_authoritative`, `terminal_missing`,
     `restart_offer`, `annotation`, and the number of tabs. The availability snapshot stays the separate `Offer`.
   - **Re-run:** `id`, `identity`, `HostKind`, `destination`, `tailscale`, `remote_farhelm`, `remote_state_dir`, display
     name, `icon`, `color`, which re-run, and whether it asks. Enabled stays the `Offer`.
   - **Remove:** `id`, `identity`, `HostKind`, display name, `icon`, `color`, whether it asks, and the destination as
     `Removal::of` resolves it (environment name, then destination, then name). Share that resolution with `Removal::of`
     instead of copying it.
4. Everything else is classified as ignored, with a short reason in the predicate:
   - **Sessions:** activity and seen times, pin, group, mute, order hold, notifications, `blocked`, trust prompts,
     `screen_yolo`, creation time and sequence.
   - **Hosts:** connection state and failure, incarnation, container check, trash epoch, wake outcome, credentials,
     `credential_warning` (a diagnostic neither item shows), tunnels and permission switches.
   - **`entry_uuid`, on both:** `#[serde(skip)]`, so the GUI always holds an empty string and comparing it protects
     nothing.
   - **`alias`, `name` and `is_session_owned`:** they count only through the display name.
   - **The rest of `environment`:** `HostKind` and the resolved destination cover what these actions use. Re-run ignores
     the environment's name, because an environment's request carries only the host id.
   - **`tailscale`, for Remove only:** Remove does not use the route.
5. A match returns the previously shown payload, whose ignored fields can be old. `remove::ask_shown` is a consumer that
   would then show old information: its summary line is the host's phase and build. Read that summary from the live
   `HostView` the function already looks up. The target, wording and consent still come from the shown host. Update the
   function's docs, and make the `R-2TZ5M` edit in this PR. No session question or request reads an ignored field.
   Re-check this when classifying fields.
6. Leave `G/hosts/refusal.rs` alone.

Why two of the matched fields stay in, though dropping them would drop fewer clicks:

- `identity`: an adoption keeps the host's `id` but puts another installation behind it, and today's full comparison
  drops that press. The cost is at most one dropped press when a new host is first contacted.
- `tailscale` on Re-run: the helm uses it to choose the route. It changes only through an explicit edit or import, never
  through connection activity.

The provider's Delete item in the host menu has no shown-frame check. That predates this plan and is out of scope. Put
it in the report, with that reason, if it is still true.

Tests (`G/prompt_tests.rs`, `G/hosts/menu/tests.rs`, `G/hosts/remove/tests.rs`, `G/session_list/menu_tests.rs`,
`G/session_pane/header_tests.rs`):

- Connection attempts, connection failure, incarnation and trash epoch do not drop a Re-run or Remove press, by click or
  Enter. The Remove question then shows the current phase but keeps the shown name and destination.
- Activity, seen, notification, pin, `blocked` and `screen_yolo` changes do not drop a press in the row menu, header,
  caret menu, recovery and resume buttons, or the Delete shortcut.
- Each of these still requires a newly shown frame: destination, environment name or fallback name with no destination,
  host identity (Re-run and Remove), Tailscale choice (Re-run), host kind, ask policy, availability, title, launch,
  stale, status, failed run, agent-ended, unknown-authoritative, tab count 0 to 1, skip preference, environment verb and
  Delete lane.
- Add the host menu tests to `R-DT3YT`'s `enforced_by`.

### PR 4: `plan/sidebar-width-drag-and-read-state/04-steady-shift-drag-header`

Suggested title: `fix(gui): hold sidebar header height steady during Shift-drag`

1. Derive `Clone` on `marking::Projection`. When the sweep starts (its first endpoint is set in `resample_pin_drag`,
   before the marks change), capture one of these on `Sweep`:
   - `PreDragHeader::CountOnly { height }` when no displayed session was marked.
   - `PreDragHeader::KeepBar { height, count_width, projection }` otherwise, holding a clone of the drawn projection.

   Capturing at the press would be too early: a push between the press and the first movement can change what is on
   screen.
2. Measure the height in one place, on the element `heading(...)` returns in `G/session_list.rs`, and the count's width
   in `marked_bar`, both with the existing `on_children_prepainted` pattern. Do not overwrite them while sweeping, and
   never call `cx.notify()` from prepaint.
3. While `sweeping()` is true, keep the live projection for row highlights and the count, and draw:
   - `CountOnly`: only "N marked", not wrapping, in the heading's box at the captured height.
   - `KeepBar`: the existing `marked_bar` button code against the frozen projection, with the live count, the captured
     height and hidden overflow. Give the count its captured width in the layout, so a longer or shorter count cannot
     re-wrap the bar and hide or move a control. The count's text itself is not clipped to that width. Focus handles
     stay mounted.
4. Every bar control is inert while sweeping. Clear all the bar's `ActionFrame`s (Stop, Delete, Start, environment) and
   capture none. Omit `on_click` and `on_key_down` on `⋯` and `Clear`, which do not use `ActionFrame`. After release the
   controls need a newly shown frame.
5. Release draws the full wrapping bar over the exact range last highlighted. `pin_drag_released` still judges the range
   once more at the release point, so a release over another row with no move before it counts where the pointer was
   released (`R-G9KB0`). Escape, a lost capture or the start row leaving restores the earlier marks and the ordinary
   header.
6. Remove `Sweep::tried`, `PinDrag::sweep_may_go_back` and its callers in `session_list.rs` and `hold.rs`. Keep
   `resample_sweep_after_layout` for scrolling, list changes and other bands above the rows. Update the comments that
   describe the old behavior: the one in `G/session_list.rs` above that resample, which gives the wrapping marked bar as
   its example, and the docs of `resample_pin_drag` in `G/session_list/pin_drag.rs`, which cite `Sweep::tried`.
7. Remove the four covered entries from `TODO.md`, found by their bold titles: "Temporarily narrow the displayed sidebar
   in narrow windows so the whole session pane fits.", "Keep the currently open session read on screen while Farhelm
   records its new output.", "Narrow menu and header safety checks so unrelated background updates do not silently drop
   clicks." and "Hold the sidebar header height steady during a Shift-drag." This is the plan's last code PR. If the
   stack is reshaped, the removal moves to whichever PR is last.

Only the list's heading (the title row or the marked bar) is held. The Hosts attention list, Delete notice, filter
refusal and truncation warning can still appear or change height during a drag, and the range then follows the rows.
Marking does not change those bands, so removing `Sweep::tried` cannot bring back two ranges taking turns.

Tests (`G/session_list/shift_drag_tests.rs`, with the real text system where wrapping matters):

- No row moves during a sweep that starts unmarked, one that starts marked, one whose bar is already wrapped by sandbox
  buttons, or one where the count grows from 9 to 10. In the 9-to-10 case every bar control also keeps its bounds.
- Release shows the full bar and keeps the exact range. Cancel restores the earlier marks and header.
- Wheel scrolling and pushed list changes still update the range.
- An attention row or notice that appears during a sweep moves the rows, and the range follows the pointer.
- A focused bar control keeps focus, and Enter, Space and Down on `⋯`, `Clear` and a lifecycle button do nothing
  mid-drag.
- These replace `a_sweeps_range_follows_the_rows_its_own_marks_move` and
  `a_still_pointer_never_makes_two_ranges_take_turns`.

## Out of scope

- The planned work that shares the 0.4-second pause and redraw guard between permission buttons and question forms.
- `G/hosts/refusal.rs`, the provider's Delete item in the host menu, and the queue item about the sidebar's edge
  ignoring drags while the rail is expanded.
- `scripts/gui-e2e-smoke.py`: its default window is wide enough that nothing here changes it.
- User-facing docs pages. See "PR discipline".

## How to run this goal

### The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`, called "the checkout the executing session
runs in". It is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file
counts as well as a `.git` directory). Never try an enclosing checkout after the nearest one fails.

Your first action is to confirm that one of that checkout's remotes points at `scode/farhelm`, over SSH or HTTPS, with
or without `.git`. If none does, stop before the resume protocol, write nothing (the log included), and report that the
goal has to be started from a checkout of `scode/farhelm`. Every project path in this file is relative to that
checkout's root. The stack's base and what is already on `main` are things to read when you start, not facts to take
from this file.

### Working log and resume protocol

The working log is this plan's record, `plan/sidebar-width-drag-and-read-state`. After the claim, run
`cargo xtask records path plan/sidebar-width-drag-and-read-state` from the checkout root. It prints the record's
directory, and `log.md` in it is the log (`plans/.agents/outside-files.md`, "Files outside the repository"). Never
create a log beside the checkout.

Right after the checkout check, invoke the `agent-resumeable` skill with that `log.md`'s absolute path, resolved at run
time:

- If the log exists, an earlier session started this plan. Read all of it and everything in the record's `notes/`, check
  it against GitHub (this plan's open PRs and what was pushed), and resume from there. GitHub wins where they disagree.
  Then do the resume check in `plans/.agents/executing.md`, "Executing one plan", step 7.
- If it does not exist, this is a fresh start.

Open your claim with an entry naming your slot and claim id. Push records when `plans/.agents/outside-files.md`, "When
records are pushed", says to. Where that skill would stop and ask the user, "Unattended fallback" below applies instead.

### Execution mode: no-workhorse

The maintainer chose this explicitly.

- Send no unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active when the
  run starts, this file is the maintainer's express instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
  without costing quality. That is your call. Concurrent agents that might conflict can run in separate worktrees or jj
  workspaces, whose results you merge back. Place those per `AGENTS.md`, "Agent scratch space".
- You own the `jjstack` stack and every PR.
- A sub-agent whose model is not available natively is launched through `scode-harness-shellout`.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the rules above
about delegation:

- the resume check (step 7);
- the cold reads of a Blocked question and of the report (steps 10 and 11);
- the spec-compliance review (steps 8 and 11);
- the final user-facing text review (step 11), which that file ties to its own model and effort.

The first three run at your own model. The review gate keeps the model and effort demanded below, and scope reassessment
runs at your own model and effort. None of them is routed through galaxy-brain.

### Resource watchdog

This is mandatory. An unattended run fans out builds and worktrees, and a full disk or an out-of-memory kill ends it
with no useful signal. Start the watchdog right after the resume protocol and before the first delegation, and keep it
going for the whole run. Do not write one of your own: use `scripts/watchdog`, the Deno script bundled with the
`scode-build-goal` skill, next to that skill's `SKILL.md`. Find the skill where your harness installs it, resolve
symlinks with `realpath`, and use that path everywhere. Its module docs describe each subcommand's output.

**What it watches.**

- The status file is `farhelm-plan-sidebar-width-drag-and-read-state-watchdog.json` in the parent directory of the
  executing checkout, derived as `scode-build-goal`, "Placing the files", derives it. It never goes in the record's
  directory. Resolve it to an absolute path at run time.
- Pass each of these to `sample` as `--path`: the root of the checkout the executing session runs in, the home
  directory, the system temporary directory, the directory holding the status file, your own scratch directory, and any
  worktree or build directory you later create on another filesystem (restart the sampler with it added). A path that no
  longer exists is measured at its nearest existing parent.
- The interval is 60 seconds.
- Use the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for one smaller
  than 20 GiB), or under 10% free while also under 20 GiB; memory, including any cgroup limit, under 10% available while
  also under 4 GiB. It reports a shortage once, again each time it loses another quarter, and once when it recovers.

**Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status files
in your scratch directory with `--interval 5`, run the same way as the real ones:

- a sampler run with `--synthetic-alert` delivers an `ALERT`;
- a sampler killed through the `pid` in its status file is reported as an exit;
- a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed.

In Codex these callbacks, like the real ones, arrive at turn ends. Stop the throwaway runs afterwards.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry
notice is routine, not an exit. A monitor exit is a monitoring failure.

**Delivery in Codex.** Load the `skillette` skill and follow its `skillette-codex-wake-on-exit` entry. Through it, arm
the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler with the same arguments as in
Claude Code, as two separate runs. Then run `check` and keep working.

- The observer goes first because it relays only events recorded after it started. The sampler never exits on purpose,
  so its run wakes the session only if it dies.
- The observer exits with status 10, printing the event, on the first event recorded after it started or on a heartbeat
  going stale (one already stale when it starts does not count). On that callback, acknowledge it and arm a fresh
  observer.
- After a `STALE`, also stop the hung sampler with `wake-on-exit stop` (which queues no wake-up), act on any alert in
  that run's `stdout.log` (it may have been unable to write the status file), and arm a new one. Then run `check` and
  act.
- Stop this session's own runs only through their handles. The wake-up arrives when the current turn ends, and only an
  interactive session with a connected client receives it. A `codex exec` session uses the fallback.

**Fallback delivery.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log,
run the sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the
status file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no watchdog
at all, which is a dead monitor: launches pause until it is installed.

**Acting on it.** Run `watchdog check --status <file>` before every new workload launch, batched with other required
observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).

- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act, not to note.
  Stop launching new delegates, remove finished worktrees and build caches this run owns, wait for or kill the delegate
  of yours most likely responsible, and resume launches only once `check` passes again. When nothing the run owns can
  free enough, record the shortage in the log as a blocker, and launches stay paused.
- A monitoring failure (a `STALE` or `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable
  source) pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one (its Monitor, its wake-on-exit run, or the `pid` in the status file) so two never write the same
  status file. A sampler that dies again before writing a sample, or a source that stays unreadable after a restart, is
  logged as a blocker and not retried before the next natural boundary, and launches stay paused.
- A `RECOVERED` or `FRESH` line needs nothing beyond that `check`.
- An alert that cannot be cleared ends the claim as `plans/.agents/executing.md`, "Executing one plan", describes in the
  paragraphs after step 12.

Other agents share this machine. Only ever remove or kill what this run made.

**Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note. When
the status file's heartbeat is still fresh at the start of a session, an earlier session's monitors are still running:
stop them through the handles the log records where that works (a resumed Codex thread can still use its own), and
otherwise kill the `pid` the status file names, before starting this session's own. Ignore callbacks from runs this
session did not arm. A resumed session runs `check` before its first launch, because the sampler does not repeat an
alert it already delivered. Stop the monitors you own (`TaskStop`, or `wake-on-exit stop`) when the plan closes.

### PR discipline

- Build a linear stack with the `jjstack` skill, one PR per section above. Bookmarks are
  `plan/sidebar-width-drag-and-read-state/<nn>-<short-name>`. Prefer bite-sized PRs, without churn: code added in one PR
  and removed in a later one means the stack should have been shaped differently.
- Restructure a PR that needs correcting instead of correcting it on top. That applies to all of this plan's open PRs,
  including ones an earlier run built.
- PRs stay drafts. Never mark one ready and never merge one.
- The base is the one `plans/.agents/executing.md`, "Executing one plan", step 6, sets up: `main@origin`, or this plan's
  own open PRs on a resume, never another plan's. Stay on it. Never rebase onto `main@origin` mid-stack or before
  delivery, whatever moves on `main`. If something there affects the stack, note it for the report. The landing monitor
  does the rebase.
- Before every push of a plan bookmark, follow step 9 of that section (confirm the claim, push the records, then the
  bookmark).
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/`, except `custom-agent-contract.md` when the public custom-agent contract
  changes, which this plan does not do. Never edit `scripts/docs-shots/`. If a docs writer could miss something subtle
  here from the diff and `CONTRACT/`, leave a short factual note in `website/docs-notes.d/`.
- Follow `AGENTS.md`, "Conventional Commits", for titles and commit messages, "Changelog fragments" for each PR's
  fragment, and "Tests and validation" for which checks to run and how to report them, as they stand when the plan
  executes. Run the golden scene check only if a golden scene is affected.
- Fold small, obvious, unambiguous fixes into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not the
  report").

### Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent. This is an explicit demand for
`opus` at `high` effort, not a unit you may choose a model for. Launch it yourself, natively or through
`scode-harness-shellout`, which owns the launch mechanics. "Fresh context" means it starts with none of your
conversation.

The reviewer has no other context, so its prompt carries the root of the checkout you run in, the commit range or
bookmark to review, this goal file's acceptance criteria and the owning PR's section, the file its findings go to (in
your scratch directory), the full text of `.agents/test-authoring.md` when tests or fixtures change, and this charter in
full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on, by fixing it or by recording evidence that the finding is wrong. Finish this
gate before launching the spec-compliance review on the same PR.

### Scope reassessment

Before implementing a substantial departure from the implementation outline, get a fresh-context review at your own
model and effort. Give it the maintainer's request, the decisions, the outline, the current diff and the proposed
departure: what changed, why it is necessary, and which simpler alternative was ruled out. Name the private file its
findings go to. Use this charter in full:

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

- For this plan, signals of a departure include a second clamping helper, read-state covers for anything but the open
  session's automatic mark, key structs for the press checks, a second list of marked-bar controls, or a new shared
  abstraction over any of these. They are examples, not a blacklist. A mechanism that does the job of an existing one,
  or a generalization the outline did not plan, counts too.
- A close reuse-versus-duplication call is a routine fork when every option stays within the agreed scope: decide it
  after the reassessment and log it as DECISION.
- Repeated corrective reviews of the same component also require reassessing whether it is needed before another repair
  round. Reuse an existing review checkpoint that can answer the question. Do not schedule periodic reviews or review
  every helper.
- Give sub-agents bounded units within the outline. New mechanisms are outside their task: one that finds it needs one
  leaves that part unimplemented and reports it back, with its checks and incomplete work stated honestly.
- What the reassessment may change is bounded by "Unattended fallback".

### Decision logging

Log major design decisions in the working log as they happen, labeled `DECISION`, with the alternatives considered. Log
especially the ones that could reasonably have gone another way. The maintainer will ask for them later, and an unlogged
decision is a hidden one.

### Unattended fallback

Nobody watches this conversation, so a question asked in it is never answered and only stalls the plan. Never ask the
maintainer anything here: no harness question tool, no approval or plan-mode prompt, no optional question, no offer of
more work, no menu of next steps, and no turn that ends waiting for a confirmation. This holds whatever a skill or the
harness suggests. Every fork goes one of two ways:

- **You decide it.** Routine forks within the agreed scope are yours. Take the option that best fits this plan, its
  Decisions and the specs, log it as DECISION, and carry on. You may also remove planner-invented machinery when the
  requested behavior and the repository constraints still hold.
- **You block.** A material scope expansion, a weakened guarantee, omitted required behavior, or a rule change that
  needs the maintainer and is not listed under "Must change" is the maintainer's decision. A review finding or a log
  entry does not authorize it. Finish the independent authorized work first, then block per
  `plans/.agents/executing.md`, "Executing one plan", step 10. Do not claim completion.

Things the maintainer should know, optional extras and possible follow-ups go into the report as statements. None of
them is a reason to stop. If a Decisions entry reduces scope, drop the excluded code and its checks instead of keeping
them as hidden requirements.

### Done criterion

The goal is achieved when every PR in the stack exists, open and as a draft, and has passed its review gate, and the
latest `## Decisions` entry, if there is one, is satisfied. Together the PRs meet the acceptance criteria. Merging is
not part of it. Delivering the report is the executor's closing step (`plans/.agents/executing.md`, "Executing one
plan", steps 11 and 12), not part of the goal.

## Spec compliance

The planning review ran in five shards over the drafted plan. This section records its joined result.

How it is used during execution:

- The execution-time review is `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11. Every PR here edits a
  spec file, so every PR gets the step-8 review before the push that first carries the edit. The whole stack gets the
  step-11 review before delivery.
- `.agents/spec-compliance-review.md`, "Repeating a review", decides whether a fix needs another pass.
- Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
  checks.
- A rule change this section does not list, if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that
  need the maintainer"), is a block. Any other unlisted rule change is made in the same work and reviewed as an explicit
  co-change.

### Must honor

A rule listed under "Must change" is not repeated here.

**Sidebar and window**

- `R-A373P`, `R-M3ANW`, `R-VJJZA`, `R-WDYX3`, `R-629FX`, `R-N25GD` (`CONTRACT/desktop-chrome-and-ui.md`): keep the
  720x560 minimum window, the floating macOS row at 617 px and below, the 296-656 px stored range with a 396 px default,
  rail expansion within the pane's floor, and a stored width independent of the rail.
- `R-WTXW1`, `R-MX3GK`, `R-FN7TM`, `R-6R5W6`, `R-FF3JB` (`CONTRACT/settings-and-preferences.md`) and `R-XNSEJ`,
  `R-ZV6NH`, `R-4ZP04` (`crates/farhelm-helm/src/preferences/CONTRACT.md`): width saves stay best effort, shared and in
  range, write one field, fall back on refusal, and a superseded reply stays silent.
- `R-Z9VG6`, `R-TH7YZ` (`crates/gui/farhelm-gui/INTERNALS.md`): keep the width hold until the latest write's reply or a
  reset.
- `R-N40W8` (`CONTRACT/direct-agents.md`) and `R-7Q1B1`, `R-K1HWE` (`G/direct_agent/INTERNALS.md`): keep the
  permission-button visibility and reveal backstop.
- `R-57121`, `R-C4V0D` (`CONTRACT/session-view.md`), `R-HVJ4R` (`crates/gui/farhelm-gui/CONTRACT.md`), `R-656ZK`
  (`G/desktop/CONTRACT.md`): keep the top row's layout, window restoration and title-band press claims.

**Read state**

- `R-PB3GC`, `R-X848T`, `R-91S3P`, `R-M47XV`, `R-7BYDX` (`CONTRACT/session-status-row.md`): automatic marks cover stale
  and ended sessions but not retired ones; the manual toggle follows the displayed state; manual Mark unread sticks,
  also when pressed during an in-flight automatic mark; automatic failures are only logged; manual failures show on the
  row.
- `R-EYMQM`, `R-7CB8V`, `R-TD12M`, `R-QCJP5`, `R-8V78A`, `R-EFWC2`, `R-Q8MNT`, `R-973R7`, `R-HNZ2V`, `R-KXH52`,
  `R-XV0HA`, `R-2XVX8`, `R-3N5WK`, `R-XJB4D`, `R-9K96Q`, `R-NDD3T`, `R-ZXCRA`, `R-KAMR0`, `R-HHT6W` (same file): muted
  rows read seen, ended icons have no toggle, status meanings, looks, menu order and hover placement are unchanged,
  blocked reads as waiting while guards read raw status, and `screen_yolo` stays display-only.
- `R-MMHRX`, `R-DQXPF`, `R-01W00` (`CONTRACT/desktop-chrome-and-ui.md`): key chips, dot help and accessible words match
  what is drawn.
- `R-08DR0`, `R-PKGSY`, `R-F7DP1`, `R-2RQ74` (`CONTRACT/session-view.md`): a stale session's status stays in its one
  band and agrees with the row.
- `R-PQZHY`, `R-NY4Y2`, `R-PFA82`, `R-J76YW`, `R-KEJ14`, `R-8X47Y`, `R-B403W`, `R-KDK16`, `R-SQRTQ`, `R-3WZXD`,
  `R-ZX8CM`, `R-TA0MY` (`G/store/CONTRACT.md`) and `R-CCZHS`, `R-BEBA1` (`crates/gui/farhelm-gui/INTERNALS.md`): only
  the UI channel feeds the store; the cover is per UI session, notifies on change, and rides on a keyless send with no
  retry.
- `R-6XCCZ`, `R-TBQ1Z`, `R-4J40Y` (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`), `R-17MA0`, `R-RQCY2`, `R-YYTPX`
  (`crates/farhelm-proto/src/gui_api/CONTRACT.md`), `R-XJBGQ`, `R-A8882`, `R-WYVYZ`, `R-8XAHJ`
  (`crates/farhelm-helm/src/session_list/CONTRACT.md`): the helm owns the record, pushes before replying, carries the
  open session, works for unreachable hosts, and handles marks in order, so a later Mark unread wins.
- `R-RXT95` (`G/session_list/INTERNALS.md`), `R-KG94Z` (`G/terminal/CONTRACT.md`): follow the current store, and leave
  the list of values held ahead of it to `R-51HMW`.

**Press safety**

- `R-G9KB0`, `R-YT23K`, `R-XRNS6` (`CONTRACT/helm-connection.md`) and `R-CYFE7`, `R-DT3YT`, `R-TS3VJ`, `R-45WFZ`,
  `R-TRBNN`, `R-GYPW2`, `R-2GRVD` (`G/prompt/CONTRACT.md`): act only on a shown target, wording, availability, consent
  and precondition. Live state may refuse but never substitute.
- `R-MSEN9`, `R-9BG71`, `R-T55JR`, `R-2SRFP`, `R-7KJS4`, `R-CR7XB`, `R-KZ5JW`, `R-HXPNJ`, `R-BTHWQ`, `R-MVW5B`,
  `R-X4PSX`, `R-G7ACS`, `R-WDCMN`, `R-849X5` (`CONTRACT/destructive-consent.md`): keep every destructive precondition,
  confirmation policy and exception, including for the bar after a drag. An open bulk question lists each target's
  current status and rewords in place when it changes.
- `R-08Z5Q`, `R-M9ES0`, `R-VFSWX`, `R-5939G`, `R-M29V6`, `R-GR8HA`, `R-WCVME`, `R-P529B`, `R-SH1ET`, `R-FPE95`
  (`G/session_list/CONTRACT.md`), `R-ZHVGQ`, `R-2AHS7` (`CONTRACT/sessions-restart.md`), `R-PAD9D`, `R-K3WPG`
  (`CONTRACT/sessions-delete.md`): keep one availability answer, live rechecks, raw-status guards, failed-run and
  ended-agent pinning, environment lanes and row reachability.
- `R-46TP5`, `R-1DHJ0`, `R-CTR2H`, `R-3TSBX`, `R-GG433`, `R-PWN9D`, `R-RDWSH`, `R-3VXG8`, `R-TB8SP`, `R-ZW3YM`,
  `R-S4T8H`, `R-5Z5D9`, `R-S63QS` (`CONTRACT/session-view.md`), `R-X3S14` (`CONTRACT/desktop-chrome-and-ui.md`) and
  `R-A8JR4`, `R-CA47T`, `R-BQP53` (`G/session_pane/CONTRACT.md`): keep top-row, split-menu, Delete-shortcut and
  recovery-card guards and wording, with the card sharing the header's shown action.
- `R-945YG`, `R-C4QBW`, `R-WP8W5` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`), `R-ZC715`
  (`crates/farhelm-helm/src/manager/CONTRACT.md`), `R-NJ35R`, `R-HG9BC` (`CONTRACT/hosts-connection.md`) and `R-E05H7`,
  `R-45V35`, `R-F1PHB`, `R-JNBM8`, `R-S9E1X`, `R-2G9MF`, `R-BTJAS`, `R-M37S7`, `R-J1X1F` (`CONTRACT/hosts-ui.md`): keep
  host re-run checks, the shown row and route, the full destination in host dialogs, rail widths, and the attention
  list's place and what it closes.

**Marking and Shift-drag**

- `R-R3HZT`, `R-M35J3`, `R-TH1N5`, `R-PTEYX`, `R-83Z5B`, `R-14JB5`, `R-R2KMC`, `R-N3XYY`, `R-4WMYZ`, `R-691HH`,
  `R-PC5WR`, `R-7PYY6`, `R-6WZNJ`, `R-EG5RF`, `R-HEN3Y`, `R-M7S37`, `R-NV3RZ`, `R-RY01J`, `R-KS7NC`, `R-3V5KZ`,
  `R-DQE51`, `R-CYJQ1`, `R-0R196`, `R-0SXN6`, `R-3VDST` (`CONTRACT/session-list.md`): keep range, count, target,
  truncation warning, order-hold, Escape, group-dot, menu and bulk-action semantics. Seen changes never reorder rows.
- `R-1S0AG`, `R-1NXGE`, `R-XHXP5` (`G/session_list/INTERNALS.md`) and `R-2P4J5` (`CONTRACT/voice-dictation.md`): keep
  the shared drag owner, edge scrolling, click admission and cancellation.

**Keyboard, components and tests**

- `R-2805S`, `R-R6TZG`, `R-DK175`, `R-1AA63`, `R-KR9GC`, `R-2J825`, `R-ZQ9X6`, `R-S0XCJ`, `R-QTNR6`, `R-W4PPP`
  (`CONTRACT/keyboard-focus.md`): menus close only when their items change; labels, roles and focus stay correct; bar
  controls stay inert to both pointer and keyboard mid-drag.
- `R-NJES0`, `R-0X2W3`, `R-CEG08` (`G/components/CONTRACT.md`) and `R-WEG51`, `R-EEJDD`, `R-D2GV0`, `R-3G09N`
  (`G/layers/CONTRACT.md`): keep control accessibility and layer behavior.
- `R-VE9DD`, `R-6A4K7`, `R-RQX27` (`crates/gui/farhelm-gui/INTERNALS.md`) and `R-1CA9Z`, `R-4K6V3`, `R-8MRC4`
  (`crates/gui/INTERNALS.md`): real text for wrapping tests, no notify during prepaint, no `cfg(test)` branches in
  production code, and the GUI crates' shared conventions.

**Root**

- `R-48XTJ`, `R-4DGJ9`, `R-F64VS`, `R-SMCM7`, `R-STXSN` (`INTERNALS.md`) and `R-KJ5VF`, `R-0GZCQ`, `R-765KA`
  (`CONTRACT/global.md`): no per-harness or per-provider branches in shared code, reconcile every contract that repeats
  a changed decision, keep identical controls consistent and failures visible, and state a narrow exception where it
  applies.

### Must change

Every edit here is **routine**: it follows directly from the request and the accepted defaults, and the maintainer's
authorization of the plan's spec updates covers it. No wording was confirmed text by text. The planning review found
none that is security-critical or changes a fundamental cross-cutting principle.

One needs a word of explanation. `R-51HMW`, `R-H800G` and `R-898GY` rest on a principle the maintainer decided on
2026-12-24: an unsaved choice never applies outside its own control. The request to show the open session as read before
the helm has recorded it overrides that clearly and intentionally, for this one narrow case (`R-F64VS`).

Each edit belongs to the PR it is listed under. Use the landing date in history entries, and update it if the PR is
amended on a later day. No rule is removed, so no ID is retired.

#### PR 1: `CONTRACT/desktop-chrome-and-ui.md`, `spec-lore/HISTORY.md`

- **`R-3WZ1J`** (routine)
  - Current summary: "The main pane keeps a 320px floor; a narrower window scrolls horizontally."
  - New summary: "The main pane keeps a 320px floor: when a window cannot fit the saved sidebar width beside it, the
    displayed sidebar narrows temporarily, down to its 296px minimum, and returns to the saved width when there is room
    again. Divider dragging and stepping start from that narrowed width, leaving out an expanded rail's extra width
    (R-629FX). A window still too narrow for both scrolls horizontally."
  - Current detail: none beyond `enforced_by`.
  - New detail: "When a window is too narrow for the saved sidebar width plus the main pane's floor, the displayed
    sidebar narrows to fit, down to its 296px minimum, without changing the stored preference. It returns to the saved
    width when the window widens. Divider dragging and keyboard stepping start from the width the window would show with
    the host rail collapsed, so an expanded rail's extra width is never saved (R-629FX), and stop at the widest it can
    show that way. Trying to widen at that limit never replaces a wider saved width. A window too narrow for 296px and
    320px together scrolls horizontally, with the floating macOS header R-M3ANW describes."
  - Update `enforced_by` with the changed and new tests.
- **`R-CG77E`** (routine)
  - Current: "Double-clicking the sidebar edge resets the width; the focused separator steps by 10px with Left and
    Right."
  - New: "Double-clicking the sidebar edge resets the width; the focused separator steps by 10px with Left and Right (in
    a narrow window from the narrowed width R-3WZ1J describes, where Right at the limit never shrinks a wider saved
    width)."
- **`R-HMEQP`** (routine)
  - Current: "The sidebar width is a helm preference shared by every client, written when a drag ends and on each
    double-click or step."
  - New: "The sidebar width is a helm preference shared by every client, written when a drag ends and on each
    double-click or step (except one that would only replace a wider saved width at a narrow window's limit, R-3WZ1J)."
- **Manifest:** add `"R-WTXW1"` to `implements_rules` in `crates/gui/farhelm-gui/CONTRACT.md`.
- **History:** "(R-3WZ1J, R-CG77E, R-HMEQP): a window too narrow for the saved sidebar width shows a narrower sidebar
  instead of clipping the session pane; the saved width is kept and comes back with room; source: the maintainer's
  `TODO.md` entry, plan `sidebar-width-drag-and-read-state`."

#### PR 2: `CONTRACT/session-status-row.md`, `spec-lore/HISTORY.md`

- **`R-G6GBH`** (routine)
  - Current: "Opening a session records its activity as seen (one marked unread that a reconnect or an app start shows
    again aside, R-91S3P), activity advancing while it stays open re-records it, and leaving an open seen running
    session refreshes its seen mark, regardless of window focus."
  - New: the current text, followed by "While an opening or activity-advance mark is in flight, this window already
    shows that activity as seen, until the helm confirms or refuses it (R-51HMW)."
  - Detail, appended: "As soon as the window dispatches an automatic read mark for the open session (on opening or on
    new output, not the refresh on leaving), its status surfaces, which include the sidebar dot, open row menu, details
    bar and stale band, treat that activity as read until the helm confirms or refuses the write (R-51HMW). A refused
    write reverts to the helm's state, and a UI-session reset drops the local cover. A manual Mark unread made meanwhile
    is applied after that mark (R-17MA0), so the session turns unread once and stays so as R-91S3P says."
  - Update `enforced_by`, and add the Mark unread test to `R-91S3P`'s.
- **`R-S6QD9`** (routine)
  - Current ending: "shared by every client; no client keeps its own copy."
  - New ending: "shared by every client; no client keeps its own copy (except the transient in-flight automatic mark
    cover on the open session, R-G6GBH)."
  - Detail, appended: "While an automatic read mark for the open session is in flight, the window treats that activity
    as read until the helm confirms or refuses it or the UI session resets (R-G6GBH, R-51HMW). The helm remains
    authoritative."
- **`R-ZYMSN`** (routine)
  - Current ending: "otherwise seen (clock-skew and unreachable-host gaps in detail)."
  - New ending: "otherwise seen (clock-skew and unreachable-host gaps in detail; this window also reads the open session
    as seen while its automatic mark is in flight, R-G6GBH)."
  - Detail, appended to the first paragraph: "While this window has an automatic read mark for the open session in
    flight, its status surfaces treat that activity as locally seen until the helm confirms or refuses it (R-G6GBH)."
- **History:** "(R-G6GBH, R-S6QD9, R-ZYMSN): while the open session's automatic read mark is in flight, the window shows
  that activity as read. Before, new output briefly turned the open session unread and closed its menu. A Mark unread
  made meanwhile does not end the cover, because the helm applies it after the automatic mark and the session would
  otherwise turn unread, read and unread again; source: the maintainer's `TODO.md` entry, plan
  `sidebar-width-drag-and-read-state`."

#### PR 2: `G/store/CONTRACT.md`, `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`

- **`R-51HMW`** (routine; narrows the 2026-12-24 principle as the request intends)
  - Current: "A control may show its own pending choice until the save's reply, and an unsaved choice never applies
    outside that control, except the layout values named in detail."
  - New: "A control may show its own pending choice until the save's reply, and an unsaved choice or in-flight write
    never applies outside that control, except the layout values and the open session's in-flight automatic read mark
    named in detail."
  - Detail, appended: "One non-layout write also applies across views while in flight. When the window dispatches an
    automatic read mark for the open session (R-G6GBH), `crates/gui/farhelm-gui/src/session_list/seen.rs` keeps a local
    cover from dispatch until the reply to that latest mark or a UI-session reset, so new output does not briefly flip
    the session to unread or close its menu. A refused write reverts to the helm's state. Manual Mark read and Mark
    unread never apply ahead of the store."
- **`R-H800G`** (routine, detail only; same narrowing)
  - Current: "an unsaved choice never applies outside that control, apart from the layout values R-51HMW names."
  - New: "an unsaved choice or in-flight write never applies outside that control, apart from the exceptions R-51HMW
    names."
- **History:** "(R-51HMW, R-H800G): the open session's in-flight automatic read mark joins the layout values as a named
  exception, narrowing the maintainer's 2026-12-24 principle; source: the maintainer's `TODO.md` entry, plan
  `sidebar-width-drag-and-read-state`."

#### PR 2: `crates/farhelm-helm/src/ui_channel/CONTRACT.md`, `spec-lore/crates/farhelm-helm/src/ui_channel/HISTORY.md`

- **`R-898GY`** (routine; same narrowing)
  - Current ending: "and an unsaved choice never applies outside that control, except as R-51HMW says."
  - New ending: "and an unsaved choice or in-flight write never applies outside that control, except as R-51HMW says."
- **History:** "(R-898GY): reworded to cover in-flight writes with R-51HMW, whose history says why the 2026-12-24
  principle was narrowed."

#### PR 2: `G/session_list/CONTRACT.md` (no history entry, since only names change)

- **`R-12H9H`** (routine, detail only)
  - Current: "the row's live mark (`status::live` in `status.rs`), which every surface that draws a status asks, the
    collapsed group's mark included;"
  - New: "the row's live mark (`status::live_with` in `status.rs`), which every surface that draws a status asks with
    the open session's in-flight read mark applied (R-G6GBH), directly, through `live_for` or through a badge, the
    collapsed group's mark included. A mute's label can ask plain `status::live`, since a muted row never reads unseen;"
  - Use the function names PR 2 ends up with.

#### PR 3: `G/prompt/CONTRACT.md`, `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`

- **`R-2TZ5M`** (routine)
  - Current: "Live state may refuse a missing or unavailable target, the tab close chord's included while its close
    button is enabled; question and request use the snapshot that admitted the press."
  - New: "Live state may refuse a missing or unavailable target, the tab close chord's included while its close button
    is enabled; question and request use the snapshot that admitted the press, except that the host removal question
    reads the host's phase and build as it opens."
  - Detail, a new paragraph: "One line is not from the snapshot. The host removal question's summary, the host's
    connection phase and build, is read from the live host as the question opens, because the press check ignores those
    fields and the snapshot's can be old. The question then freezes it with the rest (R-CYFE7). The line names no
    target, consequence or consent."
  - Add the test that the question shows the current phase to `enforced_by`.
- **`R-DT3YT`** (`enforced_by` only): add the host menu tests. Its text does not change.
- **History:** "(R-2TZ5M): the host removal question reads the host's phase and build as it opens. The host menu's press
  check stopped comparing those fields, so that connection attempts no longer drop a Remove press, and the snapshot that
  admits the press can hold an old phase; source: the maintainer's `TODO.md` entry, plan
  `sidebar-width-drag-and-read-state`."

#### PR 4: `CONTRACT/session-list.md`, `spec-lore/HISTORY.md`

- **`R-AE8SZ`** (routine)
  - Current: "Shift+drag from a row's body replaces the marks with the range to the row under the pointer; Escape, a
    lost capture or the start row leaving restores the earlier marks (details in detail)."
  - New: "Shift+drag from a row's body replaces the marks with the range to the row under the pointer, while the list's
    heading (title row or marked bar) keeps its pre-drag height and its controls do nothing until release; Escape, a
    lost capture or the start row leaving restores the earlier marks (details in detail)."
  - Current detail paragraph, replaced: "Accepted gap: marking can change the marked bar's height and so move the rows
    under a resting pointer. The range follows them, but does not return to a row it already ended on until the pointer
    moves, the wheel scrolls the list or the listing changes, and a release meanwhile keeps the marks shown. Otherwise
    two ranges could take turns."
  - New detail paragraph: "Throughout an active Shift+drag, the list's heading (its title row or marked bar) keeps its
    pre-drag height, so marking cannot push rows under the pointer. Starting with no displayed marks shows only the live
    marked count there. Starting with displayed marks keeps the bar's controls as drawn, inert to pointer and keyboard,
    and updates only the count. Release reveals the full wrapping marked bar (R-XDAA9) and keeps the exact range last
    highlighted. Other bands above the rows, such as the hosts attention list (R-BTJAS), a notice or a warning, can
    still appear, go or change height. The range then follows the rows, as it does when the list scrolls or the listing
    changes."
  - Replace the two retired tests in `enforced_by`.
- **`R-XDAA9`** (routine)
  - Current: "With any effective marks, the marked bar (count, applicable lifecycle actions, metadata menu, Clear)
    replaces the title, count and icon buttons; filters and warnings stay."
  - New: "With any effective marks, the marked bar (count, applicable lifecycle actions, metadata menu, Clear) replaces
    the title, count and icon buttons (during a Shift+drag, only the count or the bar as drawn before it, inert,
    R-AE8SZ); filters and warnings stay."
  - Detail, appended: "During an active Shift+drag the list's heading keeps its pre-drag height and shows only the
    count, or the bar's earlier controls inert if sessions were already marked. The full wrapping marked bar appears on
    release (R-AE8SZ)."
- **History:** "(R-AE8SZ, R-XDAA9): the list's heading keeps its height during a Shift+drag. This retires the accepted
  gap in which the range did not return to a row it had already ended on, which kept two ranges from taking turns while
  the marked bar wrapped; source: the maintainer's `TODO.md` entry, plan `sidebar-width-drag-and-read-state`."

### Concern answers

Reassess each against the actual diff at steps 8 and 11, and investigate any new "yes".

- `R-3BX7G`, supervisor wire: No. This is GUI only.
- `R-6D400`, terminal and agent host wire: No.
- `R-RDJKN`, release site and web: No.
- `R-ZM4W8`, persisted state: No. The width preference and the seen record keep their format, range, default and
  meaning.
- `R-QMPWJ`, running sessions across builds: No.
- `R-C5698`, installer and updater: No.
- What an older or newer component sees (wire message, protocol version, stored format, snapshot fixture): No.
- What survives a restart, or what a running session needs after an update: No. `PendingSeen` and `PreDragHeader` live
  in memory for one UI session.
- CLI surface, or what an agent sees in its terminal: No. Terminal width can change with the sidebar, as with any
  resize.
- Outbound connection, credential flow, trust decision or destructive action: **Yes**. PR 3 narrows the press checks on
  destructive actions, and PR 4 keeps bulk buttons mounted while inert. The contracts opened for it are the ones under
  "Press safety", `CONTRACT/destructive-consent.md` and `G/prompt/CONTRACT.md` above all.
- Per-harness or per-provider branch outside the places `AGENTS.md`, "Code rules", names: No.

## Release note

No release note needed.
