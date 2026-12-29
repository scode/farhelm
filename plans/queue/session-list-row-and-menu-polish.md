# Polish session list row actions, groups, ordering, and hover cards

Fix nine related everyday usability issues across the desktop app's session list and the helm's title sort: keep marked
sessions when **New group…** is refused, give disabled **Restart/Replace** accurate single-cause and mixed-cause help,
give skipped bulk **Suspend** / **Stop and suspend** / **Resume** sessions plain state-specific reasons, explain why
held row-menu metadata items and the held mute bell are unavailable, label **Pin in group** accurately for grouped
sessions, hide drag grips when no valid drop destination exists (while keeping an active grip drag's grip intact), sort
**Title A–Z** naturally over ASCII numbers, scroll newly opened sessions (or their collapsed group header) into view
when opened outside a row activation, and include ended details and stale/suspended/deleting host state in the session
hover card.

**Executor effort estimate:** Medium — nine well-bounded UX fixes across `farhelm-gui`'s `session_list` module and one
pure natural-sort comparator in `farhelm-helm/src/aggregate.rs`, sliced cleanly into three draft PRs with targeted unit
and GPUI window tests and no protocol or database schema changes.

## Checkout and project identity

This plan runs inside the checkout the executing session starts in. Every repository file path below is relative to that
checkout's root.

First, before invoking the resume protocol or writing any file (including the working log), verify that the nearest Git
worktree or Jujutsu workspace containing the current working directory (counting a `.git` file as well as a `.git` or
`.jj` directory; do not walk past it to an enclosing checkout) is a checkout of GitHub repository `scode/farhelm` — any
configured remote resolves to host `github.com`, owner `scode`, repository `farhelm` (SSH or HTTPS, with or without
`.git`). If it does not match, stop immediately, write nothing, and report that the goal must be started from a checkout
of `scode/farhelm`.

## Dependencies

Wait for `session-list-nav-switcher.md` and `session-errors-and-retry.md` to land on `main` before starting this plan
(`(after session-list-nav-switcher.md, session-errors-and-retry.md)`):

- `session-list-nav-switcher.md` updates `Subject::NewGroup` completion in `session_list/rename.rs` (ending the pointer
  order hold on `Outcome::Done(_)`) and `SessionList::sync_rows` in `session_list.rs` (scroll reset on `hold::ListId`
  change, `R-3E27M`), both of which this plan builds directly on.
- `session-errors-and-retry.md` updates `RenameEditor::save` completion in `session_list/rename.rs` and updates the
  stale host cause wording and `CauseWords` help in `session_list/status.rs` and `session_list/row.rs`
  (`"Connecting to host"`, `"Host unreachable, retrying"`, `"Local supervisor not running"`, `"Host disconnected"`),
  which this plan's hover-card **Host state** fact reuses directly.

## Goal and acceptance criteria

Complete all nine verified items below in the checkout the executing session runs in, with targeted unit and GPUI window
test coverage, matching spec updates, and finding cleanup:

1. **Keep marks when marked New group… is refused (`new-group-refusal-loses-marks`).**
   - In `crates/gui/farhelm-gui/src/session_list/rename.rs`, stop clearing marks at dispatch (`Ok(())`) when saving
     `Subject::NewGroup`. Clear the marks only when the create request succeeds (`Outcome::Done(_)`), right alongside
     `session-list-nav-switcher.md`'s hold clear and `close_later`.
   - When the helm refuses the create (for example, a duplicate group name), the modal **New group** dialog stays open
     with the refusal (`R-0GZCQ`) and the marks remain intact: retrying with a different name creates the group and
     clears the marks on success; cancelling after a refusal keeps the marked sessions selected so the user can move
     them into an existing group instead, and returns focus cleanly per `R-SA17S` / `R-DK175`.
   - Leave multi-write bulk Move, Mute, and Pin dispatch clearing untouched (`R-EG5RF` stays as-is for multi-write
     metadata actions). Because PR 1 resolves the **New group…** paragraph of
     `review_feedback_queue/small-marked-actions-clear-the-marks.md`, narrow that file per
     `review_feedback_queue/AGENTS.md`, "Lifecycle", by removing its **New group…** paragraph while keeping the Move,
     Mute, and Pin question intact (and verify its `review_feedback_queue/INDEX.md` line remains accurate — today it
     already names only Pin, Mute, Move to group, and Mark read).
   - Update `R-EG5RF` and `R-YF39B` in `CONTRACT/session-list.md` and rename/update
     `marked_new_group_sends_one_request_and_clears_marks_at_dispatch` in
     `crates/gui/farhelm-gui/src/session_list/groups_tests.rs` (testing both cancel-after-refusal keeping marks and
     retry-with-new-name clearing marks on success).
   - Remove `efforts/user-experience-tweaks/new-group-refusal-loses-marks.md` and its `INDEX.md` bullet (updating the
     `Sessions and window controls` count) in PR 1.

2. **Give disabled Restart/Replace accurate single-cause and mixed-cause help
   (`disabled-restart-replace-help-misleads`).**
   - In `crates/gui/farhelm-gui/src/session_list/bulk.rs` (`DrawnStart::unavailable`), show a specific reason whenever
     every marked non-retired session shares the same refusal cause instead of collapsing environment refusals and
     `WouldEnd` into `NONE_CAN_START` (keeping the `&'static str` return type and defining the two button-level
     constants beside `ENVIRONMENT_FROZEN` and `REPLACE_WOULD_END`):
     - Deletion wins over all other causes (`environment_refusal == Some(deleting.help)`): show `deleting.help` (which
       already explains deletion in progress or retrying deletion in Hosts, `R-4S0RT`).
     - When a target has `CannotStart::NeedsEdit(why)` — **including** when its environment is also frozen
       (`(Some(ENVIRONMENT_FROZEN), Err(CannotStart::NeedsEdit(why)))`) — its button-level reason is `why`, never the
       resume advice (because resuming the environment would not let bulk Restart/Replace start it, matching
       `cannot_start` and `frozen_needs_edit`'s precedence for `R-T6SEX` and `R-QJK5S`).
     - When a target is blocked solely by a frozen/stopped/changing environment
       (`(Some(ENVIRONMENT_FROZEN), Ok(_) | Err(CannotStart::WouldEnd))`): use a clear button-level message telling the
       user to resume it first (e.g., `"The host is suspended, stopped, or changing. Resume it, then try again."`,
       without the post-press `"Not started — this session's ..."` prefix).
     - When a target is blocked solely by `CannotStart::WouldEnd` (`(None, Err(CannotStart::WouldEnd))`): use a clear
       button-level message explaining that the marked sessions may still be running and Replace would end them,
       pointing to individual Replace in the session menu (e.g.,
       `"Marked sessions may still be running, and Replace would end them. Use Replace from the session menu to confirm."`).
     - When targets' button-level reasons differ, use `MIXED_REFUSALS` if at least one target needs **Replace with…**
       (its refusal is `CannotStart::NeedsEdit(_)`). Otherwise keep `NONE_CAN_START`, so a mix of `WouldEnd` and a
       suspended or deleting host never falsely claims sessions need **Replace with…** (`R-T6SEX`).
   - Rewrite `MIXED_REFUSALS` so it never uses `"retired sessions"` (which clashes with `"Retired container"` rows that
     are omitted from Restart/Replace and only support Delete): say
     `"None of the marked sessions can be started from here. Sessions from older versions of Farhelm, or with an agent it no longer supports, need Replace with…, and others may still be running or have a host that needs resuming or is being deleted."`
   - Update `crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs`:
     - Update `a_disabled_batch_explains_both_a_retired_and_a_running_agent` for the new `MIXED_REFUSALS` wording.
     - Update `the_button_is_unavailable_while_no_marked_session_could_start` (which asserts `NONE_CAN_START` for two
       sessions that may still be running) to assert the new single-cause `WouldEnd` text.
     - Add coverage for all-stopped/suspended environment, all-stopped selection of sessions that need **Replace
       with…**, all-deleting environment, all-`WouldEnd` disabled help, and a mix of a possibly running session and a
       suspended-host session asserting `NONE_CAN_START` without mentioning **Replace with…**.
   - Remove `efforts/user-experience-tweaks/disabled-restart-replace-help-misleads.md` and its `INDEX.md` bullet
     (updating the section count) in PR 1.

3. **Give skipped bulk Suspend, Stop and suspend, and Resume sessions plain state-specific reasons
   (`suspend-skip-reason-hides-already-suspended`).**
   - In `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs` (`eligible`), leave the earlier `env.deleting()`
     and `environment::lifecycle_refusal(host, cx)` checks untouched — transitions in progress already return the
     provider-specific `ProviderUi::changing_help` wording (`R-C2J4H`) and must not be duplicated with generic text.
     Change only the `WrongVerb` mismatch branch (cleaning up the redundant `env.changing()` check there since deletion
     and transitions already returned earlier):
     - On `Verb::Suspend` or `Verb::StopAndSuspend` when `env.resumable()` is true: distinguish stopped containers from
       suspended environments (`"Already stopped."` when `env.stopped()`, `"Already suspended."` when `env.suspended()`,
       honoring `R-0H0EZ` and `R-48XTJ` without branching on individual providers).
     - On `Verb::Resume` when `!env.resumable()` and `matches!(view.state, HostStateView::Connected { .. })`: say
       `"Already running."`.
     - For any other non-resumable phase on `Verb::Resume` (such as `Unreachable`, `Connecting`, `SignInNeeded`,
       `VersionSkew`, `OwnedElsewhere`, etc., where the host is neither suspended/stopped nor connected): keep
       `Blocker::WrongVerb.reason()` so Farhelm never falsely claims an unreachable or sign-in-blocked host is already
       running.
   - Because both the bulk question's skipped list and `DrawnEnvAction::explain`'s per-row skip line read `eligible`'s
     error string, both surfaces get the clearer reason automatically (`R-MVW5B`, `R-BTHWQ`).
   - Update `opening_hosts_during_the_check_says_it_was_not_started` in
     `crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs` (where a host suspended mid-check now reports
     `"Already suspended."` instead of `Blocker::WrongVerb.reason()`), and add targeted tests covering already
     suspended, already stopped container, already running (on Resume), a host in transition (asserting the existing
     `ProviderUi::changing_help` text), and an unreachable host on Resume.
   - Remove `efforts/user-experience-tweaks/suspend-skip-reason-hides-already-suspended.md` and its `INDEX.md` bullet
     (updating the section count) in PR 1.

4. **Explain why held metadata items in a session's menu and the held mute bell are unavailable
   (`menu-items-greyed-without-reason`).**
   - Add ONE shared hold-reason helper in `crates/gui/farhelm-gui/src/session_list/menu.rs` —
     `menu::hold_blocker(key, cx) -> Option<Blocker>` — returning `Some(Blocker::Deleting(deleting))` when
     `environment::of_key(key, cx).and_then(Environment::deleting)` is `Some`, else `Some(Blocker::Busy)` whenever
     `menu::refused(key, cx)` is true (and `None` otherwise):
     - Hover help uses `blocker.reason()` (for `Deleting`, `deleting.help`, which names Hosts on failed deletion per
       `R-4S0RT`; for `Busy`, `"Wait for the current action on this session to finish."`).
     - Menu item description uses `deleting.label` (`"Deleting…"` / `"Delete failed"`) for `Blocker::Deleting`, and
       `blocker.reason()` for `Blocker::Busy` (matching `Availability::menu_reason`). Where a held menu item shows
       `"Deleting…"` / `"Delete failed"` with the full deletion help, call `help_covers_line()` as Stop does so
       assistive technology does not hear both (`R-95RYK`).
     - Using `Blocker::Deleting` -> `Blocker::Busy` keeps Rename, Mark read/unread, Pin, Move, Move to group, Mute, the
       status dot, and the mute bell 100% consistent with `SessionAvailability` on Delete and Clone (`R-KJ5VF`), avoids
       falsely claiming the host is changing state during an `environment::reading` activity check, and avoids
       constructing a full `SessionAvailability` per row (`R-08Z5Q`, `R-WA74T`).
   - Wire `menu::hold_blocker` into:
     - Row menu items `Rename`, `Mark read` / `Mark unread` (`menu.rs`), `Pin` / `Unpin`, `Move up` / `Move down`
       (`pins.rs`), `Move to group` (`groups.rs`), and `Mute` / `Unmute` (`menu.rs`): when held, set the item's hover
       help and description from the blocker (leaving `MenuFace` comparison in `RowMenu::unchanged` working naturally
       per `R-2805S`). Keep `pins::move_items` (shared with group headers via `pins::group_move_items`) and
       `groups::move_menu` (shared with the marked menu) taking an optional session hold blocker so group-header and
       marked-menu callers pass `None` and keep their existing `busy: bool` behavior untouched.
     - `seen::dot` (`seen.rs`): call `menu::hold_blocker(session.key, cx)` instead of duplicating the deleting/busy
       lookup inline (keeping the early return when `offered_for(row, cx)` is `None`, such as on a muted waiting row
       whose mute bell owns the action).
     - `mute::bell` (`mute.rs`): when `retired::is(row)` is true, omit `" — Unmute"`, use `Role::Status`, and show
       `format!("{status} — {muted}")`; else when `let Some(blocker) = menu::hold_blocker(session.key, cx)`, omit
       `" — Unmute"`, use `Role::Status`, and show `format!("{status} — {muted} — {}", blocker.reason())` (preserving
       `R-C6WDY`).
   - Keep all hold rules unchanged (do **not** let pinning, muting, or grouping bypass environment or session holds;
     that would alter `R-4S0RT` and `R-08Z5Q`).
   - Update `R-08Z5Q` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), `R-7CB8V`
     (`CONTRACT/session-status-row.md`), and add a new rule in `CONTRACT/session-list.md` under
     `**Row and group menus**` stating that held metadata items, the mute bell, and the status dot (when it offers Mark
     read or unread) explain the hold with deletion first.
   - Add tests in `menu_tests.rs` / `environment_tests.rs` verifying that Rename, Mark read, Pin, Move up/down, Move to
     group, Mute/Unmute, the status dot, and the muted bell all show the deletion reason (including failed deletion
     pointing to Hosts) and `Blocker::Busy.reason()` during an in-flight action, an open YOLO/card question, and an
     activity read in flight (`environment::reading`), that on a held, muted waiting row the bell gives the hold reason
     while the dot keeps only the status and mute wording, and that held and retired bells omit `"Unmute"`.
   - Remove `efforts/user-experience-tweaks/menu-items-greyed-without-reason.md` and its `INDEX.md` bullet (updating the
     section count) in PR 2.

5. **Word Pin accurately for grouped sessions (`pin-to-top-stays-inside-group`).**
   - In `crates/gui/farhelm-gui/src/session_list/pins.rs`, pass `grouped: bool` (`row.group.is_some()`) into
     `pin_label`, `pin_description`, and `pin_help`:
     - Ungrouped unpinned: `"Pin to top"` / `"Keep this session above unpinned ones"` /
       `"Pin to top: keep this session above unpinned ones"`.
     - Ungrouped pinned: `"Unpin"` / `"Sort this session with the others again"` /
       `"Unpin: sort this session with the others again"`.
     - Grouped unpinned: `"Pin in group"` / `"Keep this session at the top of its group"` /
       `"Pin in group: keep this session at the top of its group"`.
     - Grouped pinned: `"Unpin"` / `"Sort this session with the rest of its group"` /
       `"Unpin: sort this session with the rest of its group"`.
   - Update `R-D1N9C` (`CONTRACT/session-list.md`) and `R-HHT6W` (`CONTRACT/session-status-row.md`, both summary and
     detail, keeping the maintainer-confirmed focus return untouched per `R-F64VS`), update unit tests in `pins.rs` and
     `pins_tests.rs`, and replace the quoted `R-HHT6W` text in the docstring of
     `pins_tests.rs::pin_and_unpin_regroup_the_list_with_the_glyph_and_the_separator` with the rule ID and what the test
     specifies.
   - Remove `efforts/user-experience-tweaks/pin-to-top-stays-inside-group.md` and its `INDEX.md` bullet (updating the
     section count) in PR 2.

6. **Draw a drag grip only when a drop can change something (`drag-handle-without-any-destination`).**
   - In `crates/gui/farhelm-gui/src/session_list/pin_drag.rs`, add a pure helper on `PinDrag`
     (`has_destination(&self, area: Area, marked_multi: bool) -> bool`) derived directly from `self.targets` so grip
     visibility and `begin_pin_drag` match `PinDrag::target` and `positional_target`'s exact valid drop destinations (we
     keep the exact 5-branch check over `self.targets` rather than a looser 2-branch shortcut so lone global pins with
     only collapsed groups and multi-marked pins with no groups also never offer a dead grip under `R-1VJTC`):
     - Multi-session marked drag (`marked_multi == true`, i.e., the row is marked and at least two marked rows are
       displayed): valid iff `self.targets.membership` contains at least one live group
       (`SessionGroupTarget::Group(_)`).
     - Single group header (`Area::Groups`): valid iff the `Area::Groups` band has at least 2 items
       (`items.len() >= 2`).
     - Single pin (`Area::Pins(source)`): valid iff its own band has `items.len() >= 2`, OR another `Area::Pins(other)`
       band (`other != source`) has `!band.items.is_empty() || band.empty.is_some()`, OR another `MembershipBand`
       (`target != source`) has `!band.append_pin.is_empty()`.
     - Single unpinned row (`Area::Unpinned(SessionGroupTarget::Ungrouped)`): valid iff `self.targets.membership` has at
       least one `SessionGroupTarget::Group(_)` (expanded or collapsed, per `R-5ER8E`).
     - Single unpinned group member (`Area::Unpinned(SessionGroupTarget::Group(_))`): always valid (ungrouped rows or
       the **Drop here to remove from group** strip accept it per `R-F9E7Q`).
   - **Preserve active grip drags and Escape cancellation (`R-7PYY6`, `R-XNTH2`) without leaking onto Shift sweeps
     (`R-1NXGE`):** `has_destination` decides only whether a grip is offered on an idle row/header and whether a press
     starts a drag in `begin_pin_drag`. The source of a grip move already in progress
     (`state.drag.as_ref().is_some_and(|d| d.source == key && d.movement().is_some())`) **keeps its grip** until the
     drag ends even if its last destination disappears mid-drag (so the grip keeps keyboard focus and `catch_escape`
     still cancels the drag on Escape), while a Shift range sweep (`Kind::Sweep`, where `d.movement()` is `None`) never
     gets a grip on a row with no destination. `area_of` stays the cancellation test.
   - Keep `record_bounds` independent of grip eligibility so rows without grips (like a retired pin, or an ungrouped row
     when a grouped row is dragged) still serve as drop targets.
   - Update `R-1VJTC` in `CONTRACT/session-list.md` (summary and detail), update `pins.rs`'s `ordered_neighbors` doc
     comment and the `pin_drag.rs` module docs
     (`**The grip.** Every movable pin that has somewhere to be dropped has one (R-1VJTC): a row with Move neighbors`),
     replace the quoted `R-1VJTC` text in the docstring of
     `pin_drag_tests.rs::movable_pins_have_a_named_grip_revealed_by_the_pointer` with the rule ID and what the test
     specifies, and update `crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs`
     (`movable_pins_have_a_named_grip_revealed_by_the_pointer`, plus new tests proving no grip appears on unpinned rows
     without groups, on a lone global pin without an expanded group, on a lone group header, or during a Shift sweep
     from an unpinned row with no groups, that grips remain present whenever a valid drop destination exists, and that
     Escape still cancels a grip drag after the last destination disappears mid-drag).
   - Remove `efforts/user-experience-tweaks/drag-handle-without-any-destination.md` and its `INDEX.md` bullet (updating
     the section count) in PR 2.

7. **Sort Title A–Z naturally over ASCII numbers (`title-order-puts-ten-before-two`).**
   - In `crates/farhelm-helm/src/aggregate.rs` (`sort_rows` for `store::ListSort::Title`), keep `sort_by_cached_key`
     (lowercasing each title once with Rust `str::to_lowercase()`, no ICU or locale dependency) and compare two
     lowercased titles by walking them together in a small private `NaturalKey(String)` wrapper (implementing
     `PartialEq` and `Eq` consistently with its `Ord`, never deriving `PartialEq`):
     - Where both are at an ASCII digit (`'0'..='9'`), consume each side's full run of ASCII digits and compare the two
       runs by numeric value without integer overflow: strip leading `'0'`s, compare significant length, then compare
       significant digits lexicographically.
     - Otherwise compare the next character on each side by code point (`char::cmp`), so non-digit vs digit keeps exact
       ordinal code-point order (e.g., `repo-1` sorts before `repo1` because `'-'` < `'1'`).
     - Equal numeric values (e.g., `repo-02` vs `repo-2`) compare equal and continue comparing the rest of the title (so
       `repo-02-a` sorts before `repo-2-b`, and `repo-2-a` sorts before `repo-02-b` regardless of creation time),
       falling through to `creation_tail` (`created_at` descending, session id ascending, host id ascending) when the
       whole titles compare equal — keeping `R-A79RS` strictly total and stable with no extra tie-break rules needed.
   - Update `R-S8RR8` in `crates/farhelm-helm/src/session_list/CONTRACT.md` (summary, detail, and `enforced_by`;
     `R-A79RS` stays true as written). Update the module docs in `crates/farhelm-helm/src/aggregate.rs` and replace the
     restated collation in the `ListSort::Title` doc comment in `crates/farhelm-helm/src/store.rs` with a concise
     citation of `R-S8RR8` (comment-only edit in `store.rs`).
   - Add a table-style unit test in `crates/farhelm-helm/src/aggregate.rs` covering `repo-1` through `repo-12`, `repo-1`
     vs `repo1`, `repo-02-a` vs `repo-2-b`, `repo-2-a` before `repo-02-b` regardless of creation time, `repo-02` vs
     `repo-2` falling through to `creation_tail`, and huge digit runs exceeding `u128::MAX`.
   - Remove `efforts/user-experience-tweaks/title-order-puts-ten-before-two.md` and its `INDEX.md` bullet (updating the
     section count) in PR 3.

8. **Scroll an opened session's row (or its collapsed group header) into view when opened outside a row activation
   (`opened-session-row-stays-off-screen`).**
   - In `crates/gui/farhelm-gui/src/session_list.rs` and `crates/gui/farhelm-gui/src/session_list/row.rs`:
     - Store `last_selected: Option<String>` and `reveal_selected: Option<String>` in `Current`. Initialize
       `last_selected` to `local_state::selected(cx)` whenever a fresh `Current` is constructed (so a UI reset that
       preserves the open session under `R-TQH4R` never looks like a newly opened session).
     - On `Gesture::Open` in `row.rs` (before `selection::switch_to`), update `last_selected = Some(key.to_owned())` and
       clear `reveal_selected = None` directly on `SessionList` — no separate short-lived marker that could go stale on
       a click of the already-open row.
     - Whenever `local_state::selected(cx)` changes from `last_selected` to a new `Some(key)`, update `last_selected`
       and arm `reveal_selected = Some(key)` unless the pointer order hold is currently active (adding a small
       `Hold::is_held(&self) -> bool` accessor over `self.held.is_some()` in `hold.rs`).
     - During `render` / `sync_rows` — **after** `session-list-nav-switcher.md`'s `ListId` scroll reset (`R-3E27M`) and
       **before** `reveal_yolo_question` / `reveal_focused`, once `hinted_width == Some(width)` — if `reveal_selected`
       is `Some(key)`:
       - While `hosts_shown` is true, wait (keep `reveal_selected` until the list is visible again).
       - If the pointer hold became active (`hold.is_held()`), drop `reveal_selected` rather than fighting the user's
         pointer or jumping later (`R-N3XYY`).
       - If any listed row's container currently holds focus (`row.container.contains_focused(window, cx)`) AND
         `replace_yolo::question_holds_focus(row_key, window, cx)` is true for that row, drop `reveal_selected` so a
         focused inline YOLO question in the list is never scrolled away (`R-1QBY8`) — checking both avoids blocking
         when a YOLO question is drawn in the open session's pane.
       - While a session-list query is in flight (`filters.listing_view().is_none()`), keep `reveal_selected` and do
         **not** act on it even if the row is already in `self.entries`, because the query's reply can arrive on a later
         frame (`R-6XCCZ`) and trigger the `ListId` scroll-to-top reset (`R-3E27M`). Act on the first settled frame
         after that reset.
       - On a settled frame, look up `key` in `self.entries`; if absent, look up the collapsed group header
         `groups::header_key(id)` whose `open_member` is `Some(_)` (representing the open session while leaving the
         group collapsed per `R-Q2579`).
       - If found at index `ix`: if `!self.row_fully_in_view(ix)`, scroll to reveal it via a small helper shared with
         `reveal_yolo_question` (`self.rows.scroll_to_reveal_item(ix)` when `self.rows.bounds_for_item(ix).is_some()`,
         else `self.rows.scroll_to(ListOffset { item_ix: ix, offset_in_item: px(0.) })`), and clear `reveal_selected`.
       - If still absent on a settled frame with no query in flight (for example, an active user filter left the session
         out), clear `reveal_selected` so it never triggers unexpectedly later.
   - Add the new reveal rule to `CONTRACT/session-list.md` (minting its ID in PR 3 with `scripts/spec-for new-id`; no
     edits needed to `R-Q2579` or `R-7XZJY`).
   - Add GPUI window tests in `crates/gui/farhelm-gui/src/session_list/list_tests.rs` covering:
     - picking a far-away session from the quick switcher scrolls it into view;
     - quick-switcher pick and launch that clear a filter, with the wider rows arriving a frame before the query reply
       (`R-6XCCZ` + `R-3E27M`);
     - opening a member of a collapsed group reveals its header without expanding it (`R-Q2579`);
     - clicking a row does not jump, and clicking the already-open row followed by a quick-switcher pick still reveals
       the switcher pick;
     - a UI reset keeping the selected session does not scroll (`R-TQH4R`);
     - an active pointer hold prevents yanking the list (`R-N3XYY`);
     - a focused YOLO question on a listed row prevents scrolling it away (`R-1QBY8`).
   - Remove `efforts/user-experience-tweaks/opened-session-row-stays-off-screen.md` and its `INDEX.md` bullet (updating
     the section count) in PR 3.

9. **Show ended details and stale/suspended/deleting host state in the session hover summary card
   (`hover-card-omits-failure-reason`).**
   - In `crates/gui/farhelm-gui/src/session_list/summary.rs` (`Summary::of`, `Fact`, `draw`) and
     `crates/gui/farhelm-gui/src/session_list/row.rs` (making `CauseWords` `pub(super)`):
     - Add a **Details** fact (placed first among facts, before **Host**) whenever an ended session carries information
       beyond its bare header word:
       - For `SessionStatus::Error`: show only `ended.host` (the escaped launch/agent failure detail from
         `status::ended_words(row, true)`) so it does not repeat `"Error — "` under the `"Error"` header.
       - For `SessionStatus::Exited`: show `status::ended_words(row, true)` (exit code or `"code unknown"`, plus any
         stop annotation).
       - Render **Details** as an escaped `HostSentence` (`R-07RYQ`, `R-V21EK`) clamped to 4 lines (`.line_clamp(4)`).
         Omit it for plain `Interrupted` (where the header already says `"Interrupted"`).
     - Add a **Host state** fact (placed right after **Details**, before **Host**) reusing the row's existing
       `Environment::of(row, collections)`, `environment::SUSPENDED_HELP`, and `row::CauseWords` with the row's exact
       precedence — deleting, then suspended, then stale cause:
       - Deleting / failed deletion: reuse `CauseWords` (`deleting.label` and `deleting.help`, prepending `name` only
         when `help` does not already include it, e.g. `"Deleting… — ..."` / `"Delete failed — ..."`), honoring
         `R-4S0RT`.
       - Suspended environment (not deleting): reuse `environment::SUSPENDED_HELP` verbatim
         (`"Suspended — processes are paused and will pick up where they left off when you resume"`), honoring `R-0H0EZ`
         (stopped containers fall through to the stale cause `"Host stopped"`, never `"Suspended"`).
       - Stale row (neither deleting nor suspended): reuse `CauseWords::cause(cause)`, prepending `name` only when
         `help` does not already include it, as for a deletion (picking up Wave-1 `session-errors-and-retry.md`'s
         `"Connecting to host"`, `"Host unreachable, retrying"`, `"Local supervisor not running"`, and
         `"Host disconnected"` names and help directly, without inventing a duplicate last-known wording and without
         falsely referencing a status word on an unclassified session).
     - Because the summary card already opens on keyboard focus (`R-G2PSX`), keyboard users in compact mode immediately
       see both the failure detail and the stale/suspended/deleting reason without having to hover a small icon.
   - Update `R-Q8MNT` in `CONTRACT/session-status-row.md` (both summary and detail, plus `enforced_by`). Update all
     three stale comments noted in review: `crates/gui/farhelm-gui/src/session_list/status.rs` (`row_badge_for`),
     `crates/gui/farhelm-gui/src/session_list/summary.rs` module docs (replacing the quoted `R-Q8MNT` text with a
     citation so it does not go stale again), and `summary.rs` (`CardStatus`).
   - Update/add tests in `crates/gui/farhelm-gui/src/session_list/summary_tests.rs` (including
     `a_compact_row_shows_the_same_card_with_its_hidden_folder` plus tests for compact `Error` launch failure without
     redundant `"Error — "` prefix, `Exited` with unknown code, stale `Running` row, stale local no-supervisor row
     asserting the card names the cause, stale unclassified row, suspended sandbox, stopped container,
     deleting/failed-deletion environment, and keyboard-focus card).
   - Remove `efforts/user-experience-tweaks/hover-card-omits-failure-reason.md` and its `INDEX.md` bullet (updating the
     section count) in PR 3.

10. **TODO bookkeeping.**
    - Remove the `TODO.md` entry referencing `plans/queue/session-list-row-and-menu-polish.md` in the final code PR (PR
      3).

## Decisions already made

- **Scope and effort alignment:** Keep all nine fixes focused, unambiguous, and within the `user-experience-tweaks`
  effort scope. Explicitly leave out speculative extras mentioned in reports:
  - Do **not** change when multi-write bulk Move, Mute, or Pin clear marks (tracked separately in
    `review_feedback_queue/small-marked-actions-clear-the-marks.md`, which PR 1 narrows to remove its resolved **New
    group…** paragraph).
  - Do **not** change whether pinning, muting, or grouping are blocked while a session or its environment is held
    (`R-4S0RT`, `R-08Z5Q`); only explain the hold via the shared `Blocker` helper on the disabled items and held bell.
  - Do **not** add an in-drag tooltip explaining how to create a group; hiding grips with no valid drop destination
    solves the dead handle cleanly while preserving active grip drags' grips.
  - Do **not** add locale-aware collation or an ICU dependency to **Title A–Z** (`R-S8RR8`); natural comparison applies
    strictly to ASCII digit runs (`0`–`9`) on top of Rust `str::to_lowercase()`, with equal numeric values continuing
    the comparison with the rest of the title and falling through to the existing creation tail when the whole titles
    compare equal.
  - Leave `running-mark-hides-restart-replace.md` out of this plan (it requires a maintainer product decision on
    `R-3V5KZ`).
- **Execution mode:** Explicit **no-workhorse** mode (the executing session works at its own model and effort;
  same-model sub-agents allowed; `scode-galaxy-brain` and `scode-model-routing` forbidden).
- **Per-PR review gate:** Option 4 — single fresh-context agent with the general review charter below on `gpt-6.3-astra`
  at `medium` reasoning effort, no skill (launched natively if available at that exact model and effort, otherwise
  through `$scode-harness-shellout`).
- **Effort brief discipline:** This is an ordinary code plan. Do **not** edit `efforts/user-experience-tweaks.md` (leave
  `Status:`, direction, existing decisions, `## Review of session-list-row-and-menu-polish`, and any new TODOs to plan
  review). Reassess the effort in the delivery report, summarizing what was learned and recommending what to take on
  next.
- **Documentation discipline:** Do **not** edit user-facing docs pages under `website/src/content/docs/` or screenshot
  specs under `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Leave an optional
  factual pointer note in `website/docs-notes.d/` only if a subtle gotcha would otherwise be missed from the diff and
  `CONTRACT/` (for example, noting that `website/src/content/docs/docs/using/session-list.mdx` still says **Pin to top**
  for grouped sessions).

## Implementation outline and requirement sources

### Requirement sources

- **User request and effort triage:** The nine verified findings under `efforts/user-experience-tweaks/`
  (`new-group-refusal-loses-marks.md`, `disabled-restart-replace-help-misleads.md`,
  `suspend-skip-reason-hides-already-suspended.md`, `menu-items-greyed-without-reason.md`,
  `pin-to-top-stays-inside-group.md`, `drag-handle-without-any-destination.md`, `title-order-puts-ten-before-two.md`,
  `opened-session-row-stays-off-screen.md`, `hover-card-omits-failure-reason.md`) and the settled triage decisions
  above.
- **Binding repository constraints:**
  - Product specs: `CONTRACT/global.md`, `CONTRACT/session-list.md`, `CONTRACT/session-status-row.md`,
    `CONTRACT/destructive-consent.md`, `CONTRACT/environments-sandbox-sessions.md`,
    `CONTRACT/environments-containers.md`, `CONTRACT/keyboard-focus.md`, `CONTRACT/launch-agent-options.md`,
    `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/launcher-flow.md`, `CONTRACT/session-view.md`,
    `CONTRACT/sessions-lifecycle.md`, `CONTRACT/helm-connection.md`, `CONTRACT/security.md`, `INTERNALS.md`.
  - Module specs: `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`,
    `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, `crates/farhelm-helm/src/session_list/CONTRACT.md`,
    `crates/farhelm-helm/src/session_list/INTERNALS.md`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`,
    `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`,
    `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, `crates/farhelm-helm/src/environment/CONTRACT.md`.
  - Repository rules: `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Code rules", "Tests and validation",
    "TODO.md and FLAKES.md"), `.agents/spec-compliance-review.md` ("Short UI operations", "Rules that need the
    maintainer", "Repeating a review"), `.agents/test-authoring.md`, `.agents/test-evidence.md`,
    `.agents/validation.md`, `.agents/user-facing-text-review.md`, `plans/AGENTS.md`, `plans/.agents/executing.md`,
    `efforts/AGENTS.md`, `review_feedback_queue/AGENTS.md` ("Lifecycle").
- **Planner-proposed implementation choices:** The concrete helper reuse, `Blocker`-based hold helper, character-walking
  natural-sort comparator, `Current` reveal state, hover-card fact reuse, and 3-PR slicing below. The executing agent
  may adjust local implementation details within the specs and acceptance criteria, logging consequential choices as
  `DECISION`.

### Existing mechanisms to reuse or generalize (avoid duplication)

1. **Modal New group… completion (`session_list/rename.rs`):**
   - Reuse the existing `Outcome::Done(_)` branch in `RenameEditor::save` (which Wave-1 `session-list-nav-switcher.md`
     already uses to clear the display hold via `WeakEntity<SessionList>` + `clear_marks: bool`). Clear marks inside
     that `Outcome::Done(_)` branch before `close_later` instead of in `Ok(())` at dispatch.
2. **Bulk Start / Bulk Environment refusal wording (`bulk.rs`, `bulk_environment.rs`):**
   - Reuse `DrawnStart::unavailable`'s existing single-reason folding loop by projecting each target's specific refusal
     (`deleting.help`, then `NeedsEdit(why)` even when frozen, then frozen-environment button copy, then `WouldEnd`
     button copy), falling back to `MIXED_REFUSALS` when targets differ and at least one needs **Replace with…** and
     keeping `NONE_CAN_START` for mixed refusals with no `NeedsEdit` target.
   - Keep `environment::lifecycle_refusal(host, cx)` unchanged for transitions (`R-C2J4H`) and reuse `env.stopped()`,
     `env.suspended()`, and `HostStateView::Connected` in `bulk_environment::eligible` rather than inventing a parallel
     host-state classifier or branching on `ProviderKind` (`R-48XTJ`).
3. **Single `Blocker`-based hold helper (`menu.rs`, `pins.rs`, `groups.rs`, `seen.rs`, `mute.rs`):**
   - Add one small `menu::hold_blocker(key, cx) -> Option<Blocker>` helper returning `Blocker::Deleting(deleting)` first
     and `Blocker::Busy` second whenever `menu::refused(key, cx)` is true. Reuse `Blocker::reason()` for hover help and
     `deleting.label` / `Blocker::reason()` for short menu descriptions across all held row-menu metadata items,
     `seen::dot`, and `mute::bell` so every control in the menu, dot, and bell agrees without building a full
     `SessionAvailability` per row (`R-08Z5Q`, `R-WA74T`, `R-KJ5VF`).
4. **Grip destination check (`pin_drag.rs`):**
   - Derive `PinDrag::has_destination(area, marked_multi)` directly from `self.targets` (which `Frame::new` already
     builds once per frame for `PinDrag::target`) instead of adding duplicate group/pin counting logic in `groups.rs` or
     `pins.rs`. Gate grip offering and `begin_pin_drag` on it, while always keeping the grip drawn for the source of an
     active grip move (`d.movement().is_some()`, `R-7PYY6`, `R-XNTH2`, `R-1NXGE`) and leaving `record_bounds` intact.
5. **Natural title sort key (`crates/farhelm-helm/src/aggregate.rs`):**
   - Keep `sort_rows`'s single `sort_by_cached_key` pass in `aggregate.rs` and replace the bare `String` key component
     with a small private `NaturalKey(String)` wrapper (with consistent `PartialEq`, `Eq`, and `Ord`) whose comparator
     walks both lowercased strings together, comparing aligned ASCII digit runs by numeric value and all other positions
     by code point, with equal numeric values continuing the title comparison and falling through to `creation_tail`
     only when the whole titles compare equal. No new crate dependency is needed.
6. **One-shot opened-session reveal (`session_list.rs`, `row.rs`):**
   - Reuse `SessionList`'s existing `LocalState` observer, `Frame`'s collapsed-group `open_member` header mapping,
     `Choice::listing_view().is_none()` for in-flight filter queries, `row_fully_in_view`, and a small scroll helper
     shared with `reveal_yolo_question` (`scroll_to_reveal_item` when measured, else `scroll_to` at offset 0 — keeping
     `reveal_yolo_question`'s taller-than-viewport and multi-frame logic separate). Never expand collapsed groups
     (`R-Q2579`).
7. **Hover card facts (`session_list/summary.rs`, `session_list/row.rs`):**
   - Reuse `status::ended_words(row, true)` (using `ended.host` alone for `Error`), `Environment::of(row, collections)`,
     `environment::SUSPENDED_HELP`, and `row::CauseWords` (made `pub(super)`) inside `Summary::of` and `Fact` rather
     than duplicating status or host-state formatting.

### Proposed PR slicing (3 PRs, linear stack)

- **PR 1 (`plan/session-list-row-and-menu-polish/01-bulk-and-new-group-polish`):**
  - Clear marked **New group…** marks on `Outcome::Done(_)` instead of at dispatch (`session_list/rename.rs`,
    `groups_tests.rs`).
  - Narrow `review_feedback_queue/small-marked-actions-clear-the-marks.md` by removing its resolved **New group…**
    paragraph (keeping the Move, Mute, and Pin question and verifying `review_feedback_queue/INDEX.md`).
  - Specific single-cause disabled **Restart/Replace** help (with deletion first, then `NeedsEdit(why)` ahead of Resume
    advice even when frozen), `MIXED_REFUSALS` without `"retired sessions"` when mixed refusals include `NeedsEdit` and
    `NONE_CAN_START` otherwise (`session_list/bulk.rs`), updating `bulk_start_tests.rs` including
    `a_disabled_batch_explains_both_a_retired_and_a_running_agent` and
    `the_button_is_unavailable_while_no_marked_session_could_start`.
  - State-specific skip reasons for bulk **Suspend** / **Stop and suspend** / **Resume** (`Already stopped.`,
    `Already suspended.`, `Already running.`, keeping `environment::lifecycle_refusal` for transitions) and updated
    `bulk_environment_tests.rs` including `opening_hosts_during_the_check_says_it_was_not_started`.
  - Spec updates: `CONTRACT/session-list.md` (`R-EG5RF`, `R-YF39B`, including updated `enforced_by` test name if
    renamed).
  - Changelog fragment under `releasing/changelog.d/`.
  - Remove `efforts/user-experience-tweaks/new-group-refusal-loses-marks.md`,
    `disabled-restart-replace-help-misleads.md`, `suspend-skip-reason-hides-already-suspended.md`, their `INDEX.md`
    bullets, and decrement the `Sessions and window controls` count in `INDEX.md`.

- **PR 2 (`plan/session-list-row-and-menu-polish/02-row-menu-pins-and-drag-grips`):**
  - Shared `menu::hold_blocker` wired into row-menu metadata items (`menu.rs`, `pins.rs`, `groups.rs`, passing `None`
    for group-header and marked-menu callers and calling `help_covers_line()` on held deleting items per `R-95RYK`),
    `seen::dot` (`seen.rs`), and `mute::bell` (`mute.rs`), with tests in `menu_tests.rs` and `environment_tests.rs`.
  - Grouped **Pin in group** / **Unpin** wording in `session_list/pins.rs`, with tests in `pins.rs` and `pins_tests.rs`.
  - Destination-aware grip gating via `PinDrag::has_destination` in `session_list/pin_drag.rs` (preserving an active
    grip move's grip and Escape cancellation while keeping Shift sweeps grip-free), updating `pins.rs`'s
    `ordered_neighbors` doc comment, the `pin_drag.rs` module docs, and `pin_drag_tests.rs`.
  - Spec updates: `CONTRACT/session-list.md` (`R-D1N9C`, `R-1VJTC`, plus new rule for held metadata items, dot, and bell
    under `**Row and group menus**` with ID minted via `scripts/spec-for new-id`), `CONTRACT/session-status-row.md`
    (`R-HHT6W`, `R-7CB8V`), and `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-08Z5Q`). In the same PR,
    replace the quoted `R-HHT6W` text in the docstring of
    `pins_tests.rs::pin_and_unpin_regroup_the_list_with_the_glyph_and_the_separator` and the quoted `R-1VJTC` text in
    that of `pin_drag_tests.rs::movable_pins_have_a_named_grip_revealed_by_the_pointer` with the rule IDs and what each
    test specifies.
  - Changelog fragment under `releasing/changelog.d/`.
  - Remove `efforts/user-experience-tweaks/menu-items-greyed-without-reason.md`, `pin-to-top-stays-inside-group.md`,
    `drag-handle-without-any-destination.md`, their `INDEX.md` bullets, and decrement the `Sessions and window controls`
    count in `INDEX.md`.

- **PR 3 (`plan/session-list-row-and-menu-polish/03-natural-title-sort-reveal-and-card`):**
  - Natural ASCII digit-run ordering in `crates/farhelm-helm/src/aggregate.rs` (`sort_rows`), updating module docs in
    `aggregate.rs`, replacing the restated collation in `crates/farhelm-helm/src/store.rs` (`ListSort::Title`) with a
    citation of `R-S8RR8`, and adding unit tests.
  - One-shot scroll-to-opened-row (or collapsed group header) for non-row-activation openings in `session_list.rs` and
    `row.rs`, initializing `last_selected` on fresh `Current`, waiting for in-flight filter queries, respecting pointer
    hold, focused list YOLO questions, and `R-Q2579`, with GPUI window tests in `list_tests.rs`.
  - **Details** and **Host state** facts in `session_list/summary.rs` reusing `row::CauseWords` and
    `environment::SUSPENDED_HELP`, updating comments in `status.rs` (`row_badge_for`) and `summary.rs` (module docs and
    `CardStatus`), and updating/adding tests in `summary_tests.rs`.
  - Spec updates: `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-S8RR8`), `CONTRACT/session-list.md` (new rule
    for revealing newly opened sessions opened outside a row activation, with ID minted via `scripts/spec-for new-id`),
    `CONTRACT/session-status-row.md` (`R-Q8MNT` summary, detail, and `enforced_by`).
  - Changelog fragment under `releasing/changelog.d/`.
  - Remove `efforts/user-experience-tweaks/title-order-puts-ten-before-two.md`,
    `opened-session-row-stays-off-screen.md`, `hover-card-omits-failure-reason.md`, their `INDEX.md` bullets, decrement
    the `Sessions and window controls` count in `INDEX.md`, and remove this plan's `TODO.md` entry.

### Validation

Follow `.agents/test-evidence.md`, `.agents/test-authoring.md`, and `## Finishing work` plus the applicable check
entries in `.agents/validation.md` (running slow Rust/GPUI builds and tests on boats or the SSH test worker when the
maintainer's settings provide them, and recording runtime tests through `python3 scripts/record-test-run.py`).
Specifically cover:

- Targeted GPUI unit/window tests in `farhelm-gui` for each PR's touched modules (`session_list::groups_tests`,
  `session_list::bulk_start_tests`, `session_list::bulk_environment_tests`, `session_list::menu_tests`,
  `session_list::environment_tests`, `session_list::pins`, `session_list::pins_tests`, `session_list::pin_drag_tests`,
  `session_list::list_tests`, `session_list::summary_tests`, `session_list::row_tests`, `session_list::compact_tests`).
- Targeted helm unit tests in `farhelm-helm` (`aggregate::tests` and title-sort tests in `sessions_tests`).
- `cargo clippy` / `cargo fmt --check` for `farhelm-gui` and `farhelm-helm`, plus `dprint check` on touched Markdown
  files.
- `python -B scripts/check-test-sleeps.py` (per `docs/test-sleep-check.md`) when Rust tests are added or edited.
- `python3 -B scripts/spec-for check` and `python3 releasing/check-changelog.py format`.
- `python3 -B scripts/todo-picker.py check` on the final PR removing the `TODO.md` entry.
- Check GUI test goldens (`scripts/check-gui-goldens.py`): if any rendered golden scene changes intentionally (for
  example, hover cards now showing **Details** / **Host state**, or grips hidden when no group exists), inspect each
  changed capture and update `crates/gui/farhelm-gui/tests/goldens.txt` per `plans/AGENTS.md`, "Trivial fixes go in the
  work, not the report".

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, introducing a locale/ICU collation
crate, adding a new drag overlay/toast layer, changing hold admission rules, or duplicating an existing status or
availability formatter), or when repeated corrective reviews keep targeting the same component, run a fresh-context
review at the executing session's own model and effort with the following charter, writing findings to a named file in
your scratch directory (supplying the request, decisions, outline, current diff, and proposed departure — what changed,
why it is necessary, and which simpler alternative was ruled out):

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

Apply the decision boundary under **Decision logging and unattended fallback** below: a close reuse-versus-duplication
call within agreed scope is a routine fork (decide after reassessment and log as `DECISION`); any material scope
expansion, weakened guarantee, or unlisted maintainer-gated rule change is a block. Give same-model sub-agents bounded
units within the outline; unapproved new mechanisms are outside their task.

## Resume protocol

Immediately after confirming the checkout identity, resolve the plan's record directory by running
`cargo xtask records path plan/session-list-row-and-menu-polish` from the checkout root, and invoke the
`agent-resumeable` skill anchored at `log.md` inside that printed directory (never beside the checkout, per
`plans/.agents/outside-files.md`, "Files outside the repository").

- If `log.md` already exists, read it in full and cross-check it against GitHub (`gh pr list`) and local VCS state
  (`jj status`, `jj log`) to resume from where the earlier session stopped (following `plans/.agents/executing.md`,
  "Executing one plan", step 7).
- If `log.md` does not exist, this is a fresh start: create it through the `agent-resumeable` protocol and keep logging
  through every milestone, decision, and PR push.

## Execution mode

This plan runs in explicit **no-workhorse** mode:

- Do **not** invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain`
  is already active when the run starts, this settled choice is the express instruction to stop it.
- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Sub-agents at the executing session's own model and effort are allowed whenever they help finish sooner without
  costing quality (at your judgment; concurrent writers may use isolated worktrees or `jj` workspaces and merge back,
  while you keep sole ownership of the `jjstack` stack and every PR).
- Launch native sub-agents where available, or use `$scode-harness-shellout` when a required model is not natively
  available.
- **Exempt required sub-agents:** The mandatory planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this
  file requires" — resume check, cold reads of Blocked questions and delivery reports, the step 11 whole-stack
  spec-compliance review, and the step 11 holistic user-facing text review — plus the per-PR review gate demanded below
  are exempt from this delegation rule and run at their specified models and efforts.

## PR discipline

- Build a clean linear stack of draft PRs using the `jjstack` skill, with bookmarks named
  `plan/session-list-row-and-menu-polish/<nn>-<short-name>` (`01-...`, `02-...`, `03-...`).
- Base the stack on `main@origin` at step 6 of `plans/.agents/executing.md`, "Executing one plan" (or on the plan's own
  open `plan/session-list-row-and-menu-polish/*` PRs when resuming). Never rebase onto `main@origin` mid-stack or before
  delivery; the landing monitor owns the single serialized careful rebase at landing (`plans/.agents/landing.md`, "A
  landing round").
- Keep all PRs as drafts. Never mark a PR ready and never merge.
- Restructure an owning PR in place rather than stacking fixup PRs on top (including open PRs built by an earlier run).
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for every commit, PR title, and changelog
  fragment.

## Review gate

- **Per-PR code review (mandatory before finishing each PR):** Option 4 — delegate a review of each PR's diff to a
  **single fresh-context agent with the general charter below on `gpt-6.3-astra` at `medium` reasoning effort, no
  skill** (launched natively if available at that exact model and effort, otherwise through `$scode-harness-shellout`;
  never embed shell launch commands here, and do not run a review swarm). Give the reviewer the repo root, the PR's
  commit range or bookmark, a named findings file in your scratch directory, and this complete charter:

  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
  > state.

  For any PR that adds or modifies tests or test fixtures, also supply `.agents/test-authoring.md` verbatim to the
  reviewer per `AGENTS.md`, "Tests and validation". Address every valid finding before moving on.
- **No per-PR spec-compliance review:** Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not** run a
  spec-compliance review per PR.
- **Whole-stack step 11 reviews:** Once the full stack satisfies the done criterion, run the single whole-stack
  spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", step 11 (from stack base to stack tip),
  and then run one holistic user-facing text review over `<stack-base>..<stack-tip>` on `gemini-4-neon` at `high` effort
  via Antigravity per `.agents/user-facing-text-review.md` (since this stack modifies user-visible labels, tooltips, and
  hover-card wording).

## Resource watchdog

Right after the resume protocol and before the first delegation or heavy build/test workload, start the
`scode-build-goal` resource watchdog to monitor disk and memory for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-session-list-row-and-menu-polish-watchdog.json` in the parent
  directory of the executing checkout (derived at run time per `scode-build-goal`, "Placing the files" — **never**
  inside the `plan/session-list-row-and-menu-polish` record directory).
- **Watched paths (`--path` to `sample`):** the root of the executing checkout, the user's home directory, the system
  temporary directory, the directory holding the status file, your session scratch directory, and any worktree or build
  directory later created on another filesystem (restart the sampler with it added).
- **Interval and defaults:** 60 seconds; default alert levels (a filesystem under 5 GiB free — or under a quarter of its
  size for one smaller than 20 GiB — or under 10% free while also under 20 GiB; memory, including any cgroup limit,
  under 10% available while also under 4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run
  `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample` with the same
  arguments, as two separate runs through `skillette-codex-wake-on-exit`, then run `check`. On an observer callback
  (exit 10), acknowledge and arm a fresh observer; after `STALE`, also stop the hung sampler via `wake-on-exit stop`,
  act on any alert in its `stdout.log`, arm a new sampler, and run `check`. A non-interactive `codex exec` session uses
  the fallback below.
- **Verification:** Before starting the real monitors in each session, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`; killing the sampler by its
  status-file `pid` is reported as an exit; `--stall-after 2` watched by an observer armed first delivers `STALE` within
  two sample intervals. Stop the throwaway runs afterwards.
- **Acting on alerts and failures:** On `ALERT`, `WORSE`, or a failing `check`, pause new launches, clean up worktrees
  or build caches you own, wait for or stop the likely culprit, and resume only once `check` passes; if nothing you own
  can free enough, log a blocker and keep launches paused. On `STALE`, `ERROR`, monitor exit, or failed `check` on
  heartbeat/readability, pause launches until monitoring is restored (stop any hung sampler first so two never write the
  same status file; log a blocker if a restarted sampler immediately dies again or a source stays unreadable). Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback:** If the harness has neither notification mechanism or verification fails, log that, run `watchdog sample`
  as a plain background process, and rely on `check` before launches and at boundaries (never poll on a timer or
  lengthen the interval). Without `deno`, launches pause until `deno` is available.
- **Lifecycle:** Record monitor handles, status/watched paths, and delivery mechanism in `log.md`, and carry watchdog
  state in handoff notes. If the status file's heartbeat is already fresh at session start, stop the earlier session's
  monitors (by recorded handle or status-file `pid`) before starting yours, ignore callbacks from runs you did not arm,
  run `check` before the first launch, and stop your owned monitors when the goal is done.

## Decision logging and unattended fallback

- Log every consequential implementation decision in `log.md` with a scannable `DECISION` label and the alternatives
  considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions": **never** ask the maintainer anything in conversation, not
  even an optional question, an offer of extra work, or a harness question prompt.
- Resolve routine implementation forks within the agreed scope and log them as `DECISION`.
- If you hit a material scope expansion, a weakened guarantee, an unresolvable conflict, or an unlisted spec rule change
  that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", do **not** guess or edit
  around it: block per `plans/.agents/executing.md`, "Executing one plan", step 10 (push consistent work, write a
  cold-read-verified Blocked question, push records, run `queue block`, and close). Things to know and optional
  follow-ups belong in the delivery report, never in a block or a conversation question.

## Done criterion

The goal is complete when:

1. A linear stack of open draft PRs (`plan/session-list-row-and-menu-polish/*`) collectively satisfies all acceptance
   criteria and spec edits, with every PR passing its `gpt-6.3-astra` `medium` review gate and applicable validation
   checks.
2. All nine resolved finding files under `efforts/user-experience-tweaks/` and their `INDEX.md` bullets (with updated
   section count) are removed in the PRs that fix them, `review_feedback_queue/small-marked-actions-clear-the-marks.md`
   is narrowed in PR 1, and this plan's `TODO.md` entry is removed in PR 3.
3. Any `## Decisions` entry on this plan is satisfied.

(Whole-stack spec-compliance review, user-facing text review, report writing, and delivery follow in step 11 of
`plans/.agents/executing.md`, "Executing one plan".)

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/session_list.rs crates/gui/farhelm-gui/src/session_list/row.rs crates/gui/farhelm-gui/src/session_list/rename.rs crates/gui/farhelm-gui/src/session_list/bulk.rs crates/gui/farhelm-gui/src/session_list/bulk_environment.rs crates/gui/farhelm-gui/src/session_list/pins.rs crates/gui/farhelm-gui/src/session_list/groups.rs crates/gui/farhelm-gui/src/session_list/pin_drag.rs crates/gui/farhelm-gui/src/session_list/selection.rs crates/gui/farhelm-gui/src/session_list/filters.rs crates/gui/farhelm-gui/src/session_list/menu.rs crates/gui/farhelm-gui/src/session_list/mute.rs crates/gui/farhelm-gui/src/session_list/seen.rs crates/gui/farhelm-gui/src/session_list/summary.rs crates/gui/farhelm-gui/src/session_list/status.rs crates/farhelm-helm/src/aggregate.rs`
- `python3 -B scripts/spec-for --part session-list`
- `python3 -B scripts/spec-for --part session-status-row`
- `python3 -B scripts/spec-for --part destructive-consent`
- `python3 -B scripts/spec-for --part environments-sandbox-sessions`
- `python3 -B scripts/spec-for --part environments-containers`

Note: PR 3 also makes a comment-only edit on `ListSort::Title` in `crates/farhelm-helm/src/store.rs` so it cites
`R-S8RR8` instead of restating the collation (checked to affect no `store` module rules; execution and landing still
route it via `--diff`).

### Must honor

- `INTERNALS.md` — `R-48XTJ` (no per-provider or per-harness branches in shared code when distinguishing stopped
  containers, suspended sandboxes, or deleting reasons), `R-F64VS` (preserve the maintainer-confirmed focus return in
  `R-HHT6W`), `R-QDBET`, `R-5HAG9`.
- `CONTRACT/global.md` — `R-KJ5VF` (consistent hold reasons across row menu, status dot, and mute bell), `R-0GZCQ`
  (refused New group never closes as succeeded and shows its refusal), `R-765KA`.
- `CONTRACT/security.md` — `R-07RYQ` (all host text in hover card Details escaped as host text).
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` — `R-V21EK` (host text in hover card Details isolated inside its
  `HostSentence`), `R-N9C6S` (host text meets app words only through a `HostSentence`), `R-95RYK` (call
  `help_covers_line()` when held deleting items show both short label and full deletion help).
- `crates/farhelm-helm/src/environment/CONTRACT.md` — `R-C2J4H`, `R-H9ZJQ` (one exhaustive UI module for provider
  wording; bulk environment transitions keep `environment::lifecycle_refusal` / `ProviderUi::changing_help`).
- `CONTRACT/session-list.md` — `R-R3HZT`, `R-PTEYX`, `R-83Z5B`, `R-Y811D`, `R-Q4DVY`, `R-87FAP`, `R-XDAA9`, `R-6WZNJ`,
  `R-KS7NC`, `R-T6SEX` (unavailable Restart/Replace help stays accurate, including frozen sessions needing Replace with…
  and mixed refusals without `NeedsEdit` keeping `NONE_CAN_START`), `R-CH7N8`, `R-4B1FS`, `R-HEN3Y`, `R-QJK5S`,
  `R-3V5KZ` (leave Restart/Replace offer condition unchanged), `R-3E27M` (scroll reset on filter/order change runs
  before opened-row reveal), `R-N3XYY`, `R-4WMYZ`, `R-PC5WR`, `R-47865`, `R-B6K0Q`, `R-EQEC0`, `R-GFF08`, `R-AAY7F`,
  `R-XX2VE`, `R-0CXN2`, `R-Q2579` (revealing an opened session in a collapsed group must not expand the group),
  `R-Z0QZC`, `R-5ER8E`, `R-F9E7Q`, `R-ZVYM2`, `R-RGZZS`, `R-ENPXD`, `R-9MWR2`, `R-9F2H5`, `R-GDDGH`, `R-BBVS2`,
  `R-588EJ`, `R-135W9`, `R-7PYY6` (Escape cancels an active grip drag even if its last destination vanishes mid-drag),
  `R-R589K`, `R-H5R6G`, `R-MYHGM` (the hover card's Host state reuses the unreachable-host cause).
- `CONTRACT/session-status-row.md` — `R-Q77HK`, `R-FPF2W`, `R-G2PSX`, `R-2XVX8`, `R-XJB4D`, `R-SEM24`, `R-RSKP3`,
  `R-ZKTPS`, `R-AW509`, `R-XV0HA`, `R-A2A3P` (stale unclassified row gets no invented status word), `R-X848T`,
  `R-EFWC2`, `R-C6WDY`, `R-311YB`, `R-A6A1B`, `R-TD12M`, `R-XNHTC`, `R-QBJXP`.
- `CONTRACT/session-view.md` — `R-6B2BH`, `R-KFDYW`.
- `CONTRACT/desktop-chrome-and-ui.md` — `R-N0X7F`, `R-4J7VJ`, `R-01W00`.
- `CONTRACT/launcher-flow.md` — `R-PZA4M`, `R-T99SW`, `R-9DXX9` (as edited by `session-list-nav-switcher.md`; the
  opened-session reveal follows it).
- `CONTRACT/sessions-lifecycle.md` — `R-SA17S`, `R-DEXZZ` (explaining a hold does not relax it).
- `CONTRACT/sessions-restart.md` — `R-9H18Q`, `R-3XDE5`, `R-ZHVGQ`.
- `CONTRACT/sessions-delete.md` — `R-GDF5Z`.
- `CONTRACT/durability-and-upgrades.md` — `R-S5M76`, `R-DJ6DB` (suspended vs stopped meanings remain distinct).
- `CONTRACT/destructive-consent.md` — `R-BTHWQ`, `R-MVW5B` (every skipped session in bulk Suspend / Stop and suspend /
  Resume keeps its reason and mark).
- `CONTRACT/environments-sandbox-sessions.md` — `R-4S0RT` (deleting / failed-deletion sessions keep all actions
  unavailable with their deletion reason, pointing to Hosts on failure), `R-14BD4`.
- `CONTRACT/environments-containers.md` — `R-0H0EZ` (stopped containers are never labelled Suspended).
- `CONTRACT/helm-connection.md` — `R-TQH4R` (a UI reset keeps the selected session without counting as a new opening).
- `CONTRACT/keyboard-focus.md` — `R-2805S` (open row menus close if held/unheld description changes shift items),
  `R-R6TZG`, `R-DK175`, `R-1AA63`, `R-GF2M4`, `R-CAC7H`, `R-ZQ9X6`, `R-59R82`.
- `CONTRACT/launch-agent-options.md` — `R-1QBY8`, `R-V6G9Y` (focused YOLO question in the list stays in view over
  opened-row reveal).
- `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` — `R-SH1ET`, `R-FPE95`.
- `crates/gui/farhelm-gui/src/session_list/INTERNALS.md` — `R-WA74T`, `R-DJ60X`, `R-XNTH2`, `R-58WSP`, `R-CGSJ0`,
  `R-KBJZH`, `R-1S0AG`, `R-JJYBY`, `R-NNG26`, `R-1NXGE` (Shift sweep shares the drag owner without drawing a grip on an
  unpinned row with no destination).
- `crates/farhelm-helm/src/ui_channel/CONTRACT.md` — `R-6XCCZ` (rows can arrive before a filter query reply).
- `crates/gui/farhelm-gui/src/focus/CONTRACT.md` — `R-7XZJY` (virtualized list owns its own scroll reveal), `R-8GH0R`.
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md` — `R-GQFTN` (the summary card's fixed width and caller-supplied
  words).
- `crates/farhelm-helm/src/session_list/CONTRACT.md` — `R-9RJ8R`, `R-YME0K`, `R-FRZG9`, `R-A79RS` (total and stable
  title order falling through to the creation tail), `R-16ZZB`.

### Must change

All edits below are routine feature-level product-part or module-contract updates that follow directly from settled
behavior; none touches security boundaries, fundamental cross-cutting principles, or genuine product ambiguity under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer":

- **`CONTRACT/session-list.md` — `R-EG5RF` (PR 1, follows directly from settled behavior):**
  - Current:
    `Bulk metadata choices reuse the ordinary writes and row-local errors, and clear the marks once their eligible writes are dispatched.`
  - Proposed:
    `Bulk metadata choices reuse the ordinary writes and row-local errors, and clear the marks once their eligible writes are dispatched, except that marked **New group…** clears the marks only once creation succeeds (R-YF39B).`
- **`CONTRACT/session-list.md` — `R-YF39B` (PR 1, follows directly from settled behavior):**
  - Current: Summary stays intact; detail ends:
    `If a session is gone without that proof, the helm creates nothing and the dialog shows its refusal.`
  - Proposed: Keep the summary intact; add to detail:
    `When opened for marked sessions, **New group…** clears the marks only once creation succeeds, so a refusal keeps the marks for retry or cancellation.`
    Update `enforced_by` for the renamed/updated `groups_tests.rs` test.
- **`CONTRACT/session-list.md` — `R-D1N9C` (PR 2, follows directly from settled behavior):**
  - Current:
    `Pin to top appends to its group's pins (or the global pins if ungrouped); Unpin keeps group membership, and re-pinning appends in that area.`
  - Proposed:
    `**Pin to top** (worded **Pin in group** for a grouped session) appends to its group's pins (or the global pins if ungrouped); **Unpin** keeps group membership, and re-pinning appends in that area.`
- **`CONTRACT/session-status-row.md` — `R-HHT6W` (PR 2, follows directly from settled behavior):**
  - Current:
    `The row menu puts Pin to top or Unpin right after the read toggle, then Move up and Move down for eligible pins (unavailable direction hidden); an accepted move closes the menu and returns focus as R-DK175 says (the moved row's menu button if it held focus).`
    Detail opens:
    `Directly after the Mark read toggle, in the menu's first metadata group, **Pin to top** / **Unpin** toggles the shared pin.`
  - Proposed: Summary:
    `The row menu puts **Pin to top** (worded **Pin in group** for a grouped session) or **Unpin** right after the read toggle, then **Move up** and **Move down** for eligible pins (unavailable direction hidden); an accepted move closes the menu and returns focus as R-DK175 says (the moved row's menu button if it held focus).`
    Detail:
    `Directly after the Mark read toggle, in the menu's first metadata group, **Pin to top** (**Pin in group** for a grouped session) / **Unpin** toggles the shared pin.`
    (Leave focus-return wording untouched per `R-F64VS`.)
- **`CONTRACT/session-list.md` — `R-1VJTC` (PR 2, follows directly from settled behavior):**
  - Current: `Hovering or focusing an eligible row reveals a grip on its left edge; dragging the grip lifts the row.`
  - Proposed: Summary:
    `Hovering or focusing an eligible row or group header that has somewhere to be dropped reveals a grip on its left edge; dragging the grip lifts the row.`
    Detail:
    `A row, lone pin or lone group header with nowhere to land offers no grip. A row being dragged keeps its grip until the drag ends, even if its last destination goes.`
    Update `enforced_by` with the new grip tests.
- **`CONTRACT/session-list.md` — new rule under `**Row and group menus**` (PR 2, follows directly from settled behavior;
  mint ID in PR 2 via `scripts/spec-for new-id`):**
  - Current: No current rule.
  - Proposed: Summary:
    `While a session is held by another action, an open question or a change to its environment, its row menu's Rename, Mark read or unread, Pin, Move, Move to group and Mute items are unavailable and say why. Its mute bell gives the same reason, and so does its status dot when that offers Mark read or unread.`
    Detail: `A deletion's own reason comes first, so a failed one points to Hosts (R-4S0RT).` Add new tests to
    `enforced_by`.
- **`crates/gui/farhelm-gui/src/session_list/CONTRACT.md` — `R-08Z5Q` (PR 2, follows directly from settled behavior):**
  - Current: Summary clause: `Rename and the status dot share menu::refused`. Detail sentence:
    `Rename and the status dot check retirement and menu::refused directly.`
  - Proposed: Summary clause:
    `Rename, the other metadata items of a session's menu, the status dot and the mute bell share menu::refused and one stated reason for it`.
    Detail: after `Rename and the status dot check retirement and menu::refused directly.`, add
    `Their reason, and that of the other metadata items and the mute bell, comes from one shared helper beside it.` Add
    new tests to `enforced_by`.
- **`CONTRACT/session-status-row.md` — `R-7CB8V` (PR 2, follows directly from settled behavior):**
  - Current:
    `A muted row's menu offers Unmute instead of Mute and hides Mark read and Mark unread; clicking the bell also unmutes, as its tooltip says.`
    (No detail body.)
  - Proposed: Summary:
    `A muted row's menu offers Unmute instead of Mute and hides Mark read and Mark unread; clicking the bell also unmutes, as its tooltip says, except on a retired session or while the session's actions are held (detail).`
    Detail:
    `While another action, an open question or a change to its environment holds the session, the bell keeps the status and the mute's words (R-C6WDY) and says why it can't unmute. On a retired session it gives only the status and the mute.`
    Add new held-bell test to `enforced_by`.
- **`crates/farhelm-helm/src/session_list/CONTRACT.md` — `R-S8RR8` (PR 3, follows directly from settled behavior):**
  - Current: Summary:
    `Title collation is Rust str::to_lowercase compared by code point: full lowercasing, not folding, not locale-aware (ß and SS stay distinct).`
    Detail second sentence: `The result is case-insensitive and otherwise ordinal.`
  - Proposed: Summary:
    `Title collation is Rust str::to_lowercase compared by code point, except that runs of ASCII digits compare by numeric value: full lowercasing, not folding, not locale-aware (ß and SS stay distinct).`
    Detail second sentence:
    `The result is case-insensitive and otherwise ordinal, apart from runs of ASCII digits (0–9), which compare by value at any length. Equal values (such as 02 and 2) compare equal, so the rest of the title decides, and titles equal throughout fall through to the creation tail (R-A79RS).`
    Keep the `Why:` sentence and add the new tests to `enforced_by`.
- **`CONTRACT/session-list.md` — new rule beside `R-Q2579` / `**Layout, title and count**` (PR 3, follows directly from
  settled behavior; mint ID in PR 3 via `scripts/spec-for new-id`):**
  - Current: No current rule.
  - Proposed: Summary:
    `When a session opens other than by activating its row (from the quick switcher, a launch, a replacement or automatic selection), scroll its row — or its collapsed group's header without expanding the group (R-Q2579) — fully into view once it is listed, also after a filter change returns the list to the top (R-3E27M). A held order, a focused YOLO question in the list, or a settled listing that omits the row leaves the list where it is (detail).`
    Detail:
    `This happens once per opening, and a row already fully in view does not move; focus does not move (R-1AA63). If the pointer is holding the order (R-N3XYY), a YOLO question in a listed row has focus (R-1QBY8), or the settled listing leaves the session out, nothing scrolls then or later. While Hosts covers the list, the reveal waits. A reset that keeps the open session is not an opening (R-TQH4R).`
    Add new window tests to `enforced_by`.
- **`CONTRACT/session-status-row.md` — `R-Q8MNT` (PR 3, follows directly from settled behavior):**
  - Current: Summary:
    `The summary card names title, status, agent, host, managed checkout, directory, start and last-activity times and the click action, and may clip in a short window (accepted gap in detail).`
    Detail first paragraph:
    `The card names the title, status, agent, host, checkout when managed, directory, start and last-activity times, and what a click does. Meaningful marks keep their own hover text. The session view provides these details in full, except the start time, which only the summary card shows.`
  - Proposed: Summary:
    `The summary card names title, status, ended details (when an exited or failed session has any beyond its status word), stale, suspended or deleting host state (when applicable), agent, host, managed checkout, directory, start and last-activity times and the click action. It cuts long ended details short and may clip in a short window (accepted gap in detail).`
    Detail first paragraph (keeping the accepted-gap paragraph):
    `The card names the title, status, agent, host, checkout when managed, directory, start and last-activity times, and what a click does. For a session that exited or failed it adds the exit code (or that it is unknown), the stop annotation or the failure, cut after a few lines. The row has the full wording (R-FPF2W). While the session's environment is suspended or being deleted, or its deletion failed, the card says so, and after a failed deletion it points to Hosts (R-4S0RT). Otherwise, if the session's status is only last-known, the card gives the cause. Meaningful marks keep their own hover text. The session view provides these details in full, except the start time and that an exit code is unknown.`
    Add new `summary_tests.rs` tests to `enforced_by`.

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No — no supervisor message, framing, hello, grid, direct-agent stream, or stored launch
    changes.
  - `R-6D400` (terminal/agent host wire): No — neither `terminal-host` nor `agent-host` is touched.
  - `R-RDJKN` (release site and web): No — no updater, feedback, or web fetch changes.
  - `R-ZM4W8` (persisted state): No — no database schema, file format, state layout, or persisted default changes. Title
    order is computed per listing and never stored; reveal state is per UI session.
  - `R-QMPWJ` (running sessions across builds): No — no session format, path, or resume compatibility changes.
  - `R-C5698` (installer and updater layout): No — no installer, updater, Mac bundle, or release-site changes.
- **Path-independent concerns:**
  - Wire messages / protocol version / persisted formats / snapshot fixtures: No.
  - Restart survival or update handoff: No.
  - Installer / updater / Mac bundle / release site: No.
  - CLI surface agents are taught or terminal content: No.
  - Outbound connections, credential flows, trust decisions, or destructive actions: No (bulk
    Suspend/Resume/Restart/Replace consent and guards are unchanged; only skip/disabled explanations and New group
    mark-clearing on success change).
  - Per-harness or per-provider branches outside mapped places (`AGENTS.md`, "Code rules"): No — stopped vs suspended
    container wording uses `Environment::stopped()` / `Environment::suspended()`, and transitions keep
    `environment::lifecycle_refusal` / `ProviderUi::changing_help`, never `ProviderKind` comparisons.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - **New group…** (`RenameEditor` in `rename.rs`) is already a modal dialog that blocks Cancel, Close, Escape, and list
    interaction while the create request is in flight (`R-SA17S`). Moving `clear_marks` from dispatch to
    `Outcome::Done(_)` preserves that modality with zero new overlap; marks cannot be edited behind the dialog.
  - All other changes in this plan are wording/tooltip improvements, grip visibility gating, pure sort comparison,
    one-shot list scrolling, and read-only hover-card facts, adding no new overlapping UI operations.

### Execution-time spec review

Run the single whole-stack spec-compliance review once at step 11 of `plans/.agents/executing.md`, "Executing one plan",
from stack base to stack tip, and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any fixes. Any
unlisted rule change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that
need the maintainer", is a block (step 10), never an agent decision.

## Release note

No release note needed.
