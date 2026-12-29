# Session list scroll, filter visibility, and quick switcher

Fix six related everyday usability issues in the desktop app's session list and quick switcher: resetting list scroll on
filter or order changes, revealing newly launched sessions hidden by active filters (and explaining hidden
non-navigating launches), matching multi-word and `host:path` queries in the quick switcher without matching hidden home
directory prefixes, showing this window's own menu group changes and Ungroup immediately when the pointer order hold is
active, and showing queued status lines for sessions waiting their turn in a bulk Restart/Replace.

## Checkout and project identity

This plan runs inside the checkout the executing session starts in. Every repository file path below is relative to that
checkout's root.

First, before invoking the resume protocol or writing any file (including the working log), verify that the nearest Git
worktree or Jujutsu workspace containing the current working directory (counting a `.git` file as well as a `.git` or
`.jj` directory; do not walk past it to an enclosing checkout) is a checkout of GitHub repository `scode/farhelm` — any
configured remote resolves to host `github.com`, owner `scode`, repository `farhelm` (SSH or HTTPS, with or without
`.git`). If it does not match, stop immediately, write nothing, and report that the goal must be started from a checkout
of `scode/farhelm`.

## Goal and acceptance criteria

Complete all six verified items below in the checkout the executing session runs in, with unit and GPUI window test
coverage and matching spec updates:

1. **Reset scroll when the list's host, filter, or order changes (`new-order-opens-list-midway`).**
   - When the session list switches to a different host filter, status filter, or sort order (`hold::ListId` changes),
     scroll the virtualized list back to the top (row 0, offset 0) instead of restoring the previous row index and
     offset, even when the new list happens to contain the exact same session keys in the same order.
   - Ordinary pushed updates to the same list (`ListId` unchanged) still preserve the scroll position
     (`a_change_to_the_listing_keeps_the_scroll_position`).
   - The reset runs before the list's own reveals. If an answer to a question on a row holds focus when the reset
     happens, the list scrolls that row back into view (`R-1QBY8`), including when the filter's reply arrives in a later
     frame than the rows it asked for (`R-6XCCZ`). Cover this with a test that pushes the rows, draws, then answers the
     query.
   - Update `R-3E27M` in `CONTRACT/session-list.md`.
   - In the PR that resolves this item, delete `efforts/user-experience-tweaks/new-order-opens-list-midway.md` and
     remove its bullet from `efforts/user-experience-tweaks/INDEX.md`.

2. **Reveal newly launched sessions hidden by filters and explain hidden non-navigating launches
   (`launch-under-filter-hides-new-session`).**
   - When a New, Clone, or quick-launch create succeeds and opens its session (the user has not moved on, `R-C6E1B`),
     check whether active sidebar filters hide the newly opened session using the session's own host and status/blocked
     state (preferring the live store row when present, else the launch reply's `SessionInfo` and `sent.exit_host`).
     Clear only the filter dimension(s) excluding that session: clear the host filter if it does not match the session's
     host, clear the status filter if it does not show the session's status/blocked state (`R-13BRV`, `R-ZXCRA`), and
     send one ordered session query (`R-RQCY2`, `R-EJKGK`) carrying any filter that stays, so the new session is listed
     and highlighted in the sidebar. If the active filters already show the new session, leave them alone. Do **not**
     add scroll-to-row here (tracked separately in `opened-session-row-stays-off-screen.md`), and leave the quick
     switcher's reset-both behavior (`R-N0X7F`) untouched (mention `switcher-pick-clears-both-filters.md` in the
     delivery report).
   - When the user moved on and a New, Clone, or quick-launch create does not open its session (`R-PZA4M`, `R-KYPFG`),
     keep the launch pill display-only and click-through (`R-FQ0R9`) and note when an active sidebar host or status
     filter hides the new session: **Started “name” (hidden by current filter)**. When no sidebar filter hides the row
     (including when only the Hosts panel covers the list), keep **Started “name”**.
   - Update `R-9DXX9`, `R-PZA4M`, and `R-KYPFG` in `CONTRACT/launcher-flow.md`.
   - In the PR that resolves this item, delete `efforts/user-experience-tweaks/launch-under-filter-hides-new-session.md`
     and remove its bullet from `efforts/user-experience-tweaks/INDEX.md`.

3. **Stop matching the hidden home prefix in the quick switcher (`switcher-matches-hidden-home-prefix`).**
   - For sessions whose working directory is shown abbreviated with `~` (`abbreviate_home`), match ordinary search terms
     (terms that do not start with `/`) only against the displayed `~/…` spelling, never against the hidden home-folder
     prefix. Typing `home`, `users`, or the account name must not match sessions solely via the hidden home prefix, so
     `"New session named …"` starts selected when nothing visibly matches.
   - Keep full-path matching available when a search term starts with `/` (or when a `host:path` term's part after the
     first `:` starts with `/`), preferring the displayed `~/…` match on ties so visible highlights win, and never
     marking characters inside the hidden home prefix.
   - Update `R-6HPXC`, `R-5Z8ZW`, and `R-KBCWJ` (`enforced_by` citation only) in `CONTRACT/desktop-chrome-and-ui.md`.
   - In the PR that resolves this item, delete `efforts/user-experience-tweaks/switcher-matches-hidden-home-prefix.md`
     and remove its bullet from `efforts/user-experience-tweaks/INDEX.md`.

4. **Support multi-word and `host:path` queries in the quick switcher (`switcher-search-cannot-combine-words`).**
   - Keep leading `tl:` template search (`R-ZXYFC`, `R-T3Z7X`) ahead of session matching so a query like `tl:~/src`
     stays a template search even if a host is named `tl`.
   - Split the trimmed query on whitespace into words and require every word to match at least one searchable value for
     the session: title, host name (displayed label and, for an environment session, the replaced alias or generated
     resource name), folder (per item 3), or — when the word contains `:` — the host name and folder joined by `:` (as
     one more searchable value matched with `best_match`, not a parsed query syntax; also testing the replaced
     environment name, and checking full path when the part after the first `:` starts with `/`).
   - Preserve single-word ranking identically (modulo item 3). For multi-word queries, rank sessions whose title matches
     every word first, then sessions whose title matches at least one word, then sessions matched only by host/folder. A
     word that matches the title takes its tier from the title, and any other word takes its best tier among the other
     values; a session's tier is that of its worst word (`WordStart < Substring < Scattered`), with an unbroken
     full-query title match breaking ties when every word matches the title, and most recent activity breaking remaining
     ties.
   - Highlight the matched characters for every matching word across the row's displayed title, host, and folder
     (splitting `host:folder` matches onto the displayed host and folder spans without marking the `:` separator or any
     hidden characters).
   - Update `R-Z5PDW`, `R-6HPXC`, and `R-5Z8ZW` in `CONTRACT/desktop-chrome-and-ui.md`.
   - In the PR that resolves this item, delete `efforts/user-experience-tweaks/switcher-search-cannot-combine-words.md`
     and remove its bullet from `efforts/user-experience-tweaks/INDEX.md`.

5. **Show this window's own menu group changes and Ungroup immediately when the pointer order hold is active
   (`menu-group-changes-look-ignored`).**
   - When this window's own **Move to group** (single-row menu or marked-rows menu, including **Remove from group** and
     **Global pins**), **New group…** dialog, or **Ungroup** (group header menu) succeeds while the pointer order hold
     is active, end the order hold on the helm's `Outcome::Done(_)` reply and redraw. Because the helm pushes order and
     membership before replying (`R-6XCCZ`), the next frame immediately draws the authoritative served layout — with
     pinned and unpinned moved rows in their new places, newly created or newly populated group headers shown, and
     ungrouped headers removed — and the next pointer activity starts a fresh hold from that frame.
   - Do **not** add new wording for externally removed held group headers (no kept requirement asks for it, and those
     headers already clear once the pointer leaves or rests for 5 seconds).
   - Keep `pin_source` drag-only (`R-C4JFM`).
   - Update `R-4WMYZ` and `R-4M6RN` in `CONTRACT/session-list.md`, `R-F23P4` in
     `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, and record the maintainer's confirmation in
     `spec-lore/HISTORY.md` under "Maintainer-confirmed decisions" (`R-SMCM7`).
   - In the PR that resolves this item, delete `efforts/user-experience-tweaks/menu-group-changes-look-ignored.md` and
     remove its bullet from `efforts/user-experience-tweaks/INDEX.md`.

6. **Show waiting status on queued bulk Restart/Replace rows (`queued-restarts-look-ignored`).**
   - Distinguish bulk-queued holds from other `Operations::hold` callers (specifically `restart::inspect`, which holds
     the session key for `Work::Restart` or `Work::Replace` during a single session's Codex (Farhelm) goal check per
     `R-C5P91`). Tag the hold explicitly at `session_list::bulk::hold` in `Operations` (mirroring `hold_setup_sign_in` /
     `hold_work`) and expose a query method on `Operations` that reports only bulk-queued Restart/Replace holds — never
     branch on harness kind.
   - While a session is queued in a bulk Restart/Replace batch waiting for its turn on its host, render **Waiting to
     restart** or **Waiting to replace** through the shared wait-line path (`outcome::wait_line`, used by the sidebar
     row, open session header, and interrupted/recovery card, `R-KJ5VF`) immediately, with no spinner and no elapsed
     seconds (so it neither starts the 2-second request clock nor turns on the 10 Hz spinner ticker early).
   - Once the row's turn starts and its request goes on the wire, transition cleanly to the existing 2-second wait clock
     and spinner behavior (`R-N3XXK`, `R-4WWSV`), and preserve `R-QJK5S` (a second Restart/Replace press still leaves
     queued rows alone with no outcome line). A single Restart/Replace waiting on its goal check must never show the
     queued line and must still show its ordinary 2-second progress line if the check is slow.
   - Do **not** add a bulk-queue cancellation feature or a batch progress counter in the marked bar (out of scope per
     the effort brief and `R-7VQSH`).
   - Update `R-E517W` in `CONTRACT/session-list.md`.
   - In the PR that resolves this item, delete `efforts/user-experience-tweaks/queued-restarts-look-ignored.md` and
     remove its bullet from `efforts/user-experience-tweaks/INDEX.md`.

7. **TODO bookkeeping.**
   - Remove the `TODO.md` entry referencing `plans/queue/session-list-nav-switcher.md` in the final code PR of the
     stack.

## Decisions already made

- **Scope and effort alignment:** Keep all six fixes focused, unambiguous, and within the `user-experience-tweaks`
  effort scope. Drop out-of-scope extras mentioned casually in reports (no bulk Restart/Replace queue cancellation, no
  marked-bar batch progress counter, no scroll-to-row on opened session, no externally-vanished header tooltip change,
  and no change to `R-N0X7F`'s quick-switcher filter reset).
- **Non-navigating Started pill (`R-KYPFG`):** Keep the launch pill display-only and click-through (`R-FQ0R9`), adding
  **(hidden by current filter)** only when an active sidebar host or status filter hides the new session.
- **Menu group changes under the pointer hold (`menu-group-changes-look-ignored`, settled by the maintainer —
  `menu-group-changes-hold-behavior`: `end-hold`):** End the pointer order hold on `Outcome::Done(_)` when this window's
  own menu group change (**Move to group**, including **Remove from group** and **Global pins**), **New group…**, or
  **Ungroup** succeeds, so the next frame draws the authoritative served layout immediately and the next pointer
  activity starts a fresh hold — rather than keeping the hold active and mutating the held layout in place. This
  confirms the planned edits to `R-4WMYZ`, `R-4M6RN`, and `R-F23P4`. No executor may reverse this choice.
- **Execution mode:** No-workhorse mode (the executing session works at its own model and effort; same-model sub-agents
  allowed; `scode-galaxy-brain` and `scode-model-routing` forbidden).
- **Per-PR review gate:** Single fresh-context reviewer on `opus` at `high` effort with the general review charter below
  (Option 1).
- **Effort brief discipline:** This is an ordinary code plan. Do **not** edit `efforts/user-experience-tweaks.md` (leave
  `Status:`, direction, existing decisions, `## Review of session-list-nav-switcher`, and any new TODOs to plan review).
  Reassess the effort in the delivery report, summarizing what was learned (including noting
  `switcher-pick-clears-both-filters.md` as a related separate finding) and recommending next steps.
- **Documentation discipline:** Do **not** edit user-facing docs pages under `website/src/content/docs/` or screenshot
  specs under `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Add a brief factual
  pointer note under `website/docs-notes.d/` only if a subtle gotcha would otherwise be missed from the diff and
  `CONTRACT/`.

## Implementation outline and requirement sources

### Requirement sources

- **User request and effort triage:** The six verified findings under `efforts/user-experience-tweaks/`
  (`new-order-opens-list-midway.md`, `launch-under-filter-hides-new-session.md`,
  `switcher-matches-hidden-home-prefix.md`, `switcher-search-cannot-combine-words.md`,
  `menu-group-changes-look-ignored.md`, `queued-restarts-look-ignored.md`) and the settled triage decisions above.
- **Binding repository constraints:**
  - Product specs: `CONTRACT/global.md`, `CONTRACT/session-list.md`, `CONTRACT/desktop-chrome-and-ui.md`,
    `CONTRACT/launcher-flow.md`, `CONTRACT/session-view.md`, `CONTRACT/sessions-lifecycle.md`,
    `CONTRACT/sessions-restart.md`, `CONTRACT/launch-agent-options.md`.
  - Module specs: `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`,
    `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`,
    `crates/gui/farhelm-gui/src/store/CONTRACT.md`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`,
    `crates/gui/farhelm-gui/src/focus/CONTRACT.md`.
  - Repository rules: `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "TODO.md and
    FLAKES.md"), `.agents/spec-compliance-review.md` ("Short UI operations", "Rules that need the maintainer",
    "Repeating a review"), `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/validation.md`,
    `plans/AGENTS.md`, `plans/.agents/executing.md`.
- **Planner-proposed implementation choices:** The concrete helper reuse, multi-word ranking tie-breakers, `Operations`
  queued-hold tag, and 3-PR slicing below. The executing agent may adjust local implementation details within the specs
  and acceptance criteria, logging consequential choices as `DECISION`.

### Existing mechanisms to reuse or generalize (avoid duplication)

1. **List identity (`hold::ListId`), scroll sync (`SessionList::sync_rows`), and focused YOLO reveal:**
   - Reuse `hold::ListId` (`crates/gui/farhelm-gui/src/session_list/hold.rs`) rather than inventing a second
     filter/order comparison key. Store `last_list: Option<hold::ListId>` in `session_list::Current` (so UI-session
     resets clear it automatically per `R-PFA82`).
   - When `last_list` changes from `Some(prev)` to a different `list_id`, reset scroll to `ListOffset::default()` in
     `SessionList::sync_rows` (`crates/gui/farhelm-gui/src/session_list.rs`), even when the new list happens to contain
     the exact same session keys in the same order. Keep existing scroll preservation when `list_id` is unchanged.
   - Ensure the scroll reset runs before the list's own reveals, and when a row's YOLO question holds focus at the time
     of a reset (including when the filter reply settles in a later frame than the pushed rows, `R-6XCCZ`), scroll that
     row back into view so `R-1QBY8` always holds.
2. **Launched-session filter check (`filters.rs`, `session_list.rs`, `launcher/launch.rs`, `launcher/pill.rs`):**
   - Leave `filters::pick_hidden` and `SessionList::picked_from_switcher` untouched (`R-N0X7F` stays separate).
   - Split `Status::shows` in `crates/gui/farhelm-gui/src/session_list/filters.rs` so a small helper accepts
     `(SessionStatus, bool /* blocked */)` directly (honoring `R-13BRV` / `R-ZXCRA` without needing a full
     `SessionRow`).
   - Reuse `session_list::window_list(window, cx)` (`crates/gui/farhelm-gui/src/session_list.rs`) to expose:
     - `session_list::reveal_launched(host, status, blocked, window, cx)`: compares the active host filter against
       `host` and the active status filter against `(status, blocked)`, clears only the dimension(s) that exclude the
       new session, and if either changed calls `send_query` carrying any remaining filter (`R-RQCY2`, `R-EJKGK`).
       (Launcher hand-offs already hide Hosts; keeping a defensive `hide_hosts` call is harmless.)
     - `session_list::launched_hidden(host, status, blocked, window, cx) -> bool`: applies the exact same comparison to
       drive `StartedReport` in `crates/gui/farhelm-gui/src/launcher/pill.rs` (true only when an active host or status
       filter hides the new session, false when visible or when only Hosts covers the list).
   - In `launcher/launch.rs` `opened`, prefer the live store `SessionRow` when present, falling back to the launch
     reply's `SessionInfo` and `sent.exit_host` (already updated in `completed()` for new environments).
3. **Quick switcher matching and highlighting (`quick_switcher.rs`):**
   - Extend `best_match`, `ranked`, `mark_positions`, and `abbreviated_path_marks` directly in
     `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs` rather than introducing a second search engine or a
     query parser.
   - Keep `tl:` template-search handling ahead of session matching (`R-ZXYFC`, `R-T3Z7X`).
   - Keep `matching_positions` and `Tier` (`WordStart < Substring < Scattered`) intact. Factor one helper that matches a
     single whitespace-separated word against title, host name(s) (shown label plus replaced environment name), folder
     (abbreviated `~/…` by default; also full `cwd` when the word starts with `/`), and — when the word contains `:` —
     `<host>:<folder>` as one more searchable value matched with `best_match` (checking full path when the part after
     the first `:` starts with `/`), and reuse the same per-word matching logic for `result_row` character highlighting
     (taking the sorted deduplicated union of matched indices across matching words for each displayed field, never
     marking the `:` separator or hidden home-prefix characters).
4. **Ending the display hold on accepted menu group actions (`hold.rs`, `menu.rs`, `groups.rs`, `rename.rs`,
   `marking.rs`, `pin_drag.rs`):**
   - Add one method on `Hold` (`crates/gui/farhelm-gui/src/session_list/hold.rs`, e.g., `Hold::clear(&mut self)`) that
     sets `self.held = None`. Do **not** reuse `Hold::stilled()`: when the **New group…** dialog closes over the rows,
     `after_menus` runs before `release_if_due` and counts the close as pointer activity, which would keep the hold.
   - Call `Hold::clear` and `cx.notify()` on `Outcome::Done(_)` for:
     - single-row **Move to group** (including **Remove from group** and **Global pins**) and group-header **Ungroup**
       via `menu::send_with` (`crates/gui/farhelm-gui/src/session_list/menu.rs`);
     - marked-rows **Move to group** via `groups::move_marked` / `MarkedMoves`
       (`crates/gui/farhelm-gui/src/session_list/groups.rs`, `marking.rs`, `pin_drag.rs`), distinguishing a menu move
       (ends the hold on each `Outcome::Done(_)` reply, keeps `pin_source` drag-only per `R-C4JFM`) from a cross-area
       drag (keeps existing `Hold::crossed` + `pin_source` behavior);
     - **New group…** via `Subject::NewGroup` in `crates/gui/farhelm-gui/src/session_list/rename.rs` (supplying the
       `WeakEntity<SessionList>` for both single-row and marked-row **New group…** alongside a `clear_marks: bool`
       flag).
   - Because the helm pushes order and membership before replying (`R-6XCCZ`), the next frame immediately renders the
     authoritative served layout (moved pinned/unpinned rows, new/populated headers, removed ungrouped header), and the
     next pointer activity captures a fresh hold.
5. **Queued Restart/Replace indicator (`Operations::hold_queued` / `Operations::queued` and `outcome::wait_line`):**
   - Do **not** key on bare `InFlight::is_held()`: `restart::inspect` (`session_list/restart.rs:595-627`) also calls
     `Operations::hold` with `Work::Restart` / `Work::Replace` during a single session's Codex (Farhelm) goal check
     (from header/card Restart and launcher goal checks, `R-C5P91`).
   - Following the existing `hold_setup_sign_in` / `hold_work` pattern in `crates/gui/farhelm-gui/src/operations.rs`,
     add a small queued-hold tag on `InFlight` set only by `session_list::bulk::hold` (e.g., `Operations::hold_queued`)
     and expose a `pub` query (`pub fn queued(&self, key: &OpKey) -> Option<Work>`) that returns `Some(work)` only while
     that key is held as bulk-queued. Note explicitly in PR 3 that this new `pub` item changes no store contract because
     it only reports existing reservation state to the GUI.
   - Extend `outcome::wait_line` (`crates/gui/farhelm-gui/src/session_list/outcome.rs`) so that when `ops.queued(key)`
     returns `Some(Work::Restart)` or `Some(Work::Replace)`, it renders the static queued line (**Waiting to restart** /
     **Waiting to replace**, `Role::Status` when `announce` is true, distinct element id such as
     `{surface}-{noun}-queued-{key}`). Because `session_list/row.rs`, `session_pane/header.rs`, and
     `session_pane/card.rs` all render through `outcome::wait_line` / `outcome::row_wait_line`, all three surfaces stay
     consistent (`R-KJ5VF`) with no duplicated code. Keep `outcome::spins` returning `false` for held Restart/Replace
     rows so no 10 Hz spinner ticker runs.

### Proposed PR slicing (3 PRs, linear stack)

- **PR 1 (`plan/session-list-nav-switcher/01-list-scroll-and-filter-reveal`):**
  - Scroll reset on `hold::ListId` change plus focused YOLO question re-reveal across push/reply frames
    (`session_list.rs`, `list_tests.rs`).
  - Filter reveal on navigating New/Clone/quick-launch + hidden-by-filter wording on non-navigating `StartedReport`
    (`session_list/filters.rs`, `session_list.rs`, `launcher/launch.rs`, `launcher/pill.rs`, `filters/tests.rs`,
    `launch_tests.rs`, `pending_tests.rs`), including a test verifying that clearing only the host filter preserves an
    active status filter in the sent query (`R-RQCY2`, `R-EJKGK`).
  - Update stale doc comments in `SessionList::sync_rows`, `launch::opened`, and `launcher/pill.rs` module docs, and the
    docstrings that quote the old `R-PZA4M` and `R-KYPFG` text in `launcher/launch_tests.rs`
    (`a_launch_the_user_moved_on_from_moves_nothing`) and `session_pane/tests.rs`
    (`a_first_launch_the_user_moved_on_from_selects_nothing`), citing rule IDs rather than restating rules.
  - Spec updates: `CONTRACT/session-list.md` (`R-3E27M`), `CONTRACT/launcher-flow.md` (`R-9DXX9`, `R-PZA4M`, `R-KYPFG`).
  - Changelog fragment under `releasing/changelog.d/`.
  - Remove `efforts/user-experience-tweaks/new-order-opens-list-midway.md`,
    `efforts/user-experience-tweaks/launch-under-filter-hides-new-session.md`, and their `INDEX.md` bullets.

- **PR 2 (`plan/session-list-nav-switcher/02-quick-switcher-search`):**
  - Stop matching hidden home prefixes on non-`/` words + multi-word and `host:path` matching, ranking, and character
    marking while preserving `tl:` template-search priority (`session_list/quick_switcher.rs`,
    `session_list/quick_switcher/tests.rs`).
  - Rewrite `abbreviating_home_keeps_the_selected_path_occurrence` to the new rule (and move its `enforced_by` citation
    from `R-KBCWJ` to `R-5Z8ZW`), update `a_folder_is_found_and_marked_as_it_is_shown` and
    `an_environment_session_is_found_by_its_label_and_by_the_name_it_replaces` docstrings/expectations, and add a test
    searching `tl:~/src` when a host is named `tl`.
  - Update stale doc comments in the `quick_switcher.rs` module docs and `quick_switcher::ranked` (citing `R-6HPXC`).
  - Spec updates: `CONTRACT/desktop-chrome-and-ui.md` (`R-Z5PDW`, `R-6HPXC`, `R-5Z8ZW`, and `R-KBCWJ` `enforced_by`).
  - Changelog fragment under `releasing/changelog.d/`.
  - Remove `efforts/user-experience-tweaks/switcher-matches-hidden-home-prefix.md`,
    `efforts/user-experience-tweaks/switcher-search-cannot-combine-words.md`, and their `INDEX.md` bullets.

- **PR 3 (`plan/session-list-nav-switcher/03-hold-group-moves-and-queued-starts`):**
  - End the display hold on accepted menu group moves (**Move to group**, **Remove from group**, **Global pins**), **New
    group…**, and **Ungroup** (`session_list/hold.rs`, `session_list/groups.rs`, `session_list/menu.rs`,
    `session_list/marking.rs`, `session_list/rename.rs`, `session_list/pin_drag.rs`, `groups_tests.rs`,
    `pins_tests.rs`), covering pinned single-row menu moves, **Global pins**, mixed marked moves, **New group…**,
    **Ungroup**, and keyboard Ungroup focus recovery (`R-60DWB`, `R-8GH0R`, `R-C6Q1P`).
  - Tagged bulk-queued holds in `Operations` (`hold_queued` / `queued`) + queued **Waiting to restart** / **Waiting to
    replace** line in `outcome::wait_line` across row, header, and recovery card (`operations.rs`,
    `session_list/outcome.rs`, `session_list/bulk.rs`, `session_list/bulk_start_tests.rs`,
    `session_pane/header_tests.rs` / `card_tests.rs`, `operations_tests.rs`), including a test that a single Codex
    (Farhelm) Restart waiting on its goal check shows no queued line and still shows the ordinary 2-second progress line
    if slow, and updating the docstring of `bulk_start_tests.rs::a_second_press_leaves_the_rows_already_starting_alone`
    to state `b` shows only its queued line and no outcome line. Note in the PR description that the new `pub`
    `Operations` query changes no store contract.
  - Update stale doc comments in `hold.rs` module docs, `groups::move_marked`, `bulk.rs` module docs, and
    `outcome::wait_line` / `row_wait_line` (citing rule IDs rather than restating rules).
  - Spec updates: `CONTRACT/session-list.md` (`R-4WMYZ`, `R-4M6RN`, `R-E517W`),
    `crates/gui/farhelm-gui/src/session_list/INTERNALS.md` (`R-F23P4`), and a dated entry in `spec-lore/HISTORY.md`
    under "Maintainer-confirmed decisions" (`R-SMCM7`) citing `R-4WMYZ`, `R-4M6RN`, and `R-F23P4`: the maintainer chose
    to end the pointer order hold when this window's own menu group move, New group… or Ungroup succeeds, rather than
    keep the hold and move the held rows in place, so the result shows at once; source: planning question
    `menu-group-changes-hold-behavior` of plan `session-list-nav-switcher`.
  - Changelog fragment under `releasing/changelog.d/`.
  - Remove `efforts/user-experience-tweaks/menu-group-changes-look-ignored.md`,
    `efforts/user-experience-tweaks/queued-restarts-look-ignored.md`, their `INDEX.md` bullets, and the `TODO.md` entry
    referencing `plans/queue/session-list-nav-switcher.md`.

### Validation

Follow `.agents/test-evidence.md`, `.agents/test-authoring.md`, and the applicable check entries in
`.agents/validation.md` (running slow Rust/GPUI builds and tests on boats or the SSH test worker when the maintainer's
settings provide them, and recording runtime tests through `python3 scripts/record-test-run.py`). Specifically cover:

- Targeted GPUI unit/window tests in `farhelm-gui` for each PR's touched modules (`session_list::list_tests`,
  `session_list::filters::tests`, `launcher::launch_tests`, `launcher::pending_tests`,
  `session_list::quick_switcher::tests`, `session_list::groups_tests`, `session_list::pins_tests`,
  `session_list::bulk_start_tests`, `session_pane::header_tests`, `session_pane::card_tests`, `operations_tests`).
- `cargo clippy` / `cargo fmt --check` for `farhelm-gui`, `dprint check` on touched Markdown/config files.
- `python -B scripts/check-test-sleeps.py` (per `docs/test-sleep-check.md`) when Rust tests are added or edited.
- `python3 -B scripts/spec-for check` and `python3 releasing/check-changelog.py format`.
- `python3 -B scripts/todo-picker.py check` on the final PR removing the `TODO.md` entry.
- If any rendered GUI golden scene changes intentionally, verify and update `crates/gui/farhelm-gui/tests/goldens.txt`
  per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report".

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, introducing a new interactive
pill/toast layer, a new search index or query parser, a new cancellation protocol, a duplicate of an existing helper, or
a generalization not planned here), or when repeated corrective reviews keep targeting the same component, run a
fresh-context review at the executing session's own model and effort with the following charter, writing findings to a
named file in your scratch directory (supplying the request, decisions, outline, current diff, and proposed departure —
what changed, why it is necessary, and which simpler alternative was ruled out):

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
`cargo xtask records path plan/session-list-nav-switcher` from the checkout root, and invoke the `agent-resumeable`
skill anchored at `log.md` inside that printed directory (never beside the checkout, per
`plans/.agents/outside-files.md`, "Files outside the repository").

- If `log.md` already exists, read it in full and cross-check it against GitHub (`gh pr list`) and local VCS state
  (`jj status`, `jj log`) to resume from where the earlier session stopped (following `plans/.agents/executing.md`,
  "Executing one plan", step 7).
- If `log.md` does not exist, this is a fresh start: create it through the `agent-resumeable` protocol and keep logging
  through every milestone, decision, and PR push.

## Execution mode

This plan runs in **no-workhorse mode**:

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
  `plan/session-list-nav-switcher/<nn>-<short-name>` (`01-...`, `02-...`, `03-...`).
- Base the stack on `main@origin` at step 6 of `plans/.agents/executing.md`, "Executing one plan" (or on the plan's own
  open `plan/session-list-nav-switcher/*` PRs when resuming). Never rebase onto `main@origin` mid-stack or before
  delivery; the landing monitor owns the single serialized careful rebase at landing.
- Keep all PRs as drafts. Never mark a PR ready and never merge.
- Restructure an owning PR in place rather than stacking fixup PRs on top (including open PRs built by an earlier run).
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for every commit, PR title, and changelog
  fragment.

## Review gate

- **Per-PR code review (mandatory before finishing each PR):** Delegate a review of each PR's diff to a **single
  fresh-context reviewer on `opus` at `high` effort** (via native sub-agent if available at that exact model and effort,
  otherwise via `$scode-harness-shellout`; do not run a review swarm). Give the reviewer the repo root, the PR's commit
  range or bookmark, a named findings file in your scratch directory, and this complete charter:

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
  via Antigravity per `.agents/user-facing-text-review.md` (since this stack modifies user-visible labels/status text).

## Resource watchdog

Right after the resume protocol and before the first delegation or heavy build/test workload, start the
`scode-build-goal` resource watchdog to monitor disk and memory for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-session-list-nav-switcher-watchdog.json` in the parent directory
  of the executing checkout (derived at run time per `scode-build-goal`, "Placing the files" — **never** inside the
  `plan/session-list-nav-switcher` record directory).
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

## Dependencies

None.

## Done criterion

The goal is complete when:

1. A linear stack of open draft PRs (`plan/session-list-nav-switcher/*`) collectively satisfies all acceptance criteria
   and spec edits, with every PR passing its `opus` `high` review gate and applicable validation checks.
2. All six resolved finding files under `efforts/user-experience-tweaks/` and their `INDEX.md` bullets are removed in
   the PRs that fix them, and the plan's `TODO.md` entry is removed in the final code PR.
3. Any `## Decisions` entry on this plan is satisfied.

(Whole-stack spec-compliance review, user-facing text review, report writing, and delivery follow in step 11 of
`plans/.agents/executing.md`, "Executing one plan".)

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `INTERNALS.md` — `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-48XTJ` (record the confirmed hold change in
  `spec-lore/HISTORY.md`, reconcile all three hold rules, and keep per-harness dispatch out of shared code).
- `CONTRACT/global.md` — `R-KJ5VF` (controls performing the same operation share state and presentation across sidebar
  row, session header, and recovery card), `R-0GZCQ` (failed operations surface concrete errors; dialogs never close as
  succeeded), `R-765KA`.
- `CONTRACT/session-list.md` — `R-N3XYY`, `R-691HH`, `R-PC5WR`, `R-AFZW1`, `R-3ZX81`, `R-BBVS2`, `R-GDDGH` (order hold
  for everything this window did not do, cross-area drag moves, open menu/naming/sweep hold retention when the pointer
  leaves or stays still, in-place updates and bottom arrivals); `R-9MZAJ`, `R-0BYNZ`, `R-13BRV`, `R-MQ0PF`, `R-P9JZX`,
  `R-19DWA`, `R-S7722`, `R-5XCGX`, `R-V16F1` (filter query, counts, empty state, order preservation); `R-YRP81`,
  `R-7VQSH`, `R-QJK5S`, `R-87FAP`, `R-Q4DVY`, `R-JB2D0` (bulk per-host pacing, queued persistence, silent skip on second
  press, mark clearing, non-blocking); `R-YF39B`, `R-AAY7F`, `R-XX2VE`, `R-GFF08`, `R-MRV4N`, `R-C17C9` (Move to group
  destinations, pin placement, New group…, Ungroup, empty group cleanup); `R-H5R6G` (virtualized list, all rows
  reachable).
- `CONTRACT/desktop-chrome-and-ui.md` — `R-WTM2M`, `R-KBCWJ`, `R-4F4BY`, `R-S1SXV`, `R-DMFYA`, `R-N0X7F`, `R-WEFH2`,
  `R-3MAZA`, `R-SXMET` (quick switcher opening, row layout and `~` abbreviation, selection stability, New/Quick launch
  rows, switcher hidden-pick reset-both behavior, `tl:` template search).
- `CONTRACT/launcher-flow.md` — `R-C6E1B` (moved-on rule for opening a launched session), `R-T99SW` (Replace/Replace
  with and Restart with navigation unchanged), `R-E733N` (progress pill during pending launch).
- `CONTRACT/launch-agent-options.md` — `R-1QBY8`, `R-V6G9Y` (keep a focused YOLO question's answer in view when the
  question returns to its row, including across filter-change resets).
- `CONTRACT/keyboard-focus.md` — `R-ZQ9X6` (focus follows the thing when a focused YOLO question returns to its row).
- `CONTRACT/hosts-ui.md` — `R-DCX45`, `R-84SW3` (leaving Hosts via existing path).
- `CONTRACT/session-view.md` — `R-KFDYW` (filtering over an already-open session does not deselect it), `R-269TH`,
  `R-G9MQX`.
- `CONTRACT/session-status-row.md` — `R-ZXCRA`, `R-3N5WK` (a blocked session matches the Waiting filter).
- `CONTRACT/notifications-alerts.md` — `R-J5VZS` (clearing a filter for a launch plays no sound for revealed statuses).
- `CONTRACT/sessions-lifecycle.md` — `R-4WWSV` (active Replace spinner/host/seconds after ~2 s), `R-DEXZZ`, `R-FYHV7`,
  `R-WPQ75`.
- `CONTRACT/sessions-restart.md` — `R-N3XXK` (active Restart spinner/host/seconds after ~2 s across row, header, and
  card), `R-S3ZQR` (reply-bound waiting line belongs to a sent request, never to a queued row).
- `CONTRACT/harness-codex.md` — `R-D5TWK` (bulk Restart checks each goal at its turn).
- `crates/farhelm-proto/src/gui_api/CONTRACT.md` — `R-RQCY2` (session queries stay ordered on the query lane).
- `crates/farhelm-helm/src/ui_channel/CONTRACT.md` — `R-6XCCZ`, `R-898GY` (rows arrive before the reply, and held
  layouts change only on that reply), `R-EJKGK`, `R-4J40Y` (session queries are channel-local and carry the filter that
  stays; the open session rides outside the filter).
- `crates/farhelm-helm/src/session_list/CONTRACT.md` — `R-F0H4X` (blocked reads as waiting in the helm's list).
- `crates/farhelm-helm/src/sessions/CONTRACT.md` — `R-C5P91` (a goal check is not a queue).
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md` — `R-FQ0R9`, `R-TP5EW`, `R-8WQ97` (pills take no input and are not
  layers; click-through launch pill slot).
- `crates/gui/farhelm-gui/src/focus/CONTRACT.md` — `R-7XZJY` (the session list does its own revealing), `R-60DWB`,
  `R-8GH0R`, `R-C6Q1P` (focus lands on a valid home when an ungrouped header disappears).
- `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` — `R-A8JR4`, `R-CA47T`, `R-BQP53` (recovery card consent,
  questions, and dismissal unchanged).
- `crates/gui/farhelm-gui/src/templates/CONTRACT.md` — `R-ZXYFC`, `R-T3Z7X` (a leading `tl:` is a template search, never
  a host name).
- `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md` — `R-0N5E1` (a goal check holds the source's key without
  being queued or sent).
- `crates/gui/farhelm-gui/src/store/CONTRACT.md` — `R-PFA82`, `R-XC6EG` (UI-session reset drops transient list state and
  operations cleanly), `R-H800G`, `R-NY4Y2`.
- `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` — `R-SH1ET`, `R-12H9H`, `R-08Z5Q`, `R-0AM7N`.
- `crates/gui/farhelm-gui/src/session_list/INTERNALS.md` — `R-WA74T`, `R-DJ60X`, `R-GKGJR`, `R-C4JFM`, `R-KBJZH`.

### Must change

Each PR adds its new tests to the `enforced_by` of every rule below whose new behavior they check.

1. **`R-3E27M`** (`CONTRACT/session-list.md`, PR 1) — _follows directly from settled behavior_:
   - **Current:** Summary: `Changing the list's host, filter or order is not held: it applies at once.` Detail:
     `Why: changing host, filter or order is asking for a different list.`
   - **Planned:** Summary:
     `Changing the list's host, filter or order is not held: it applies at once and scrolls the list back to the top.`
     Detail: add that ordinary pushed updates to the same list keep the scroll position, while asking for a different
     host, filter, or order opens at the top of the new list (while preserving `R-1QBY8` when a row's YOLO question
     holds focus).

2. **`R-9DXX9`** (`CONTRACT/launcher-flow.md`, PR 1) — _follows directly from settled behavior_:
   - **Current:** Summary:
     `A launch that opens its session uses ordinary sidebar selection (closing Hosts) and terminal reveal decides focus.`
   - **Planned:** Summary:
     `A launch that opens its session uses ordinary sidebar selection (closing Hosts), and terminal reveal decides focus. New (including quick launch) and Clone also clear each sidebar filter that hides the opened session.`
     Detail:
     `Only a filter that leaves the new session out is cleared: the host choice, the status filter or both. Filters that already show it stay.`

3. **`R-PZA4M`** (`CONTRACT/launcher-flow.md`, PR 1) — _follows directly from settled behavior (aligns summary and
   detail with `R-KYPFG`)_:
   - **Current:** Summary first sentence:
     `When New (including quick launch) or Clone identifies the session without opening it, the session only appears in the sidebar.`
     Detail first sentence: `The session appears in the sidebar; the selected session …`
   - **Planned:** Summary first sentence:
     `When New (including quick launch) or Clone identifies the session without opening it, the session only joins the session list, where a filter or Hosts can hide it (R-KYPFG).`
     (rest of summary unchanged). Detail first sentence:
     `The session joins the session list, where a filter or the Hosts panel can hide its row (R-KYPFG says so when a filter does); the selected session …`
     (rest of detail unchanged).

4. **`R-KYPFG`** (`CONTRACT/launcher-flow.md`, PR 1) — _follows directly from settled behavior_:
   - **Current:** Summary:
     `When New (including quick launch) or Clone identifies the session without opening it, a display-only "Started “name”" pill shows for about four seconds and keeps nothing busy.`
     Detail:
     `The pill says **Started “name”** when New (including quick launch) or Clone identifies the session without opening it, including when a filter or Hosts hides the new row. It does not keep the launcher or its draft busy; New and shortcuts can start a fresh launch immediately.`
   - **Planned:** Summary:
     `When New (including quick launch) or Clone identifies the session without opening it, a display-only "Started “name”" pill shows for about four seconds and keeps nothing busy. It adds "(hidden by current filter)" when the sidebar's host or status filter hides the new row.`
     Detail:
     `The pill says **Started “name”**, or **Started “name” (hidden by current filter)** when the sidebar's host or status filter hides the new row. Hosts covering the list does not count as a filter. It does not keep the launcher or its draft busy; New and shortcuts can start a fresh launch immediately.`

5. **`R-Z5PDW`**, **`R-6HPXC`**, **`R-5Z8ZW`**, and **`R-KBCWJ`** (`CONTRACT/desktop-chrome-and-ui.md`, PR 2) — _follow
   directly from settled behavior_:
   - **`R-Z5PDW` Current:** Summary:
     `The quick switcher matches a case-insensitive subsequence across sessions on all hosts, independent of the sidebar's host selector.`
   - **`R-Z5PDW` Planned:** Summary:
     `The quick switcher splits typed text at spaces and finds the sessions, on all hosts and independent of the sidebar's host selector, where every word matches the title, host name, folder or host:folder as a case-insensitive subsequence (which folder spelling: R-6HPXC).`
   - **`R-6HPXC` Current:** Summary:
     `Quick switcher ranking: title matches first, then word-start, unbroken and scattered tiers, then most recent activity (details).`
     Detail matches both full directory and abbreviated `~` directory for all queries.
   - **`R-6HPXC` Planned:** Summary:
     `Quick switcher ranking: sessions whose title matches every word, then those whose title matches some, then those matched only by host or folder; within each, word-start, unbroken and scattered tiers, then most recent activity. A folder shown with ~ matches as shown, and by its full path only for a word that starts with /, or whose part after the first : does (details).`
     Detail (replacing first three sentences and the "In the second group" sentence; keeping word-start definition and
     empty-query sentence):
     `Every word must match the title, the host name, the folder or, if it contains :, the host name and folder joined by :. For a session in its own sandbox or container, both the label that the row shows and the name that label replaces (the environment's alias, else its generated resource name) count as the host name, also in a joined word. The folder is matched as the row shows it, with the home folder as ~ (R-KBCWJ). Its full path counts too for a word that starts with /, or for a joined word whose part after the first : does. Sessions whose title matches every word come first, then those whose title matches at least one, then the rest. A word that matches the title takes its tier from the title, and any other word takes the best tier among the other values. A session's tier is that of its worst word: unbroken at a word start, then unbroken anywhere, then scattered. When every word matches the title and the tiers are equal, a title that holds the whole typed text unbroken comes first. Most recent activity comes first among equally good matches.`
   - **`R-5Z8ZW` Current:** Summary:
     `Matching characters in the values a row shows are marked at the first word-start occurrence, else the first unbroken one, else the leftmost scattered characters.`
   - **`R-5Z8ZW` Planned:** Summary:
     `For each typed word, matching characters in the values a row shows are marked at the first word-start occurrence, else the first unbroken one, else the leftmost scattered characters.`
     Detail (replacing first sentence, keeping second):
     `Characters are marked in each matching value that the row shows. A host:folder word marks its characters in the host name and the folder, never the colon between them. Characters matched in something the row does not show, such as the part of a full path shown as ~, are not marked.`
     Cite the rewritten `abbreviating_home_keeps_the_selected_path_occurrence` test in `enforced_by`.
   - **`R-KBCWJ` Planned (`enforced_by` only):** Remove `abbreviating_home_keeps_the_selected_path_occurrence` from
     `R-KBCWJ`'s `enforced_by` (moving it to `R-5Z8ZW`); `R-KBCWJ`'s text stays unchanged.

6. **`R-4WMYZ`** and **`R-4M6RN`** (`CONTRACT/session-list.md`, PR 3), **`R-F23P4`**
   (`crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, PR 3), and **`spec-lore/HISTORY.md`** (PR 3) — _confirmed
   with the maintainer (end the pointer order hold when a menu group change, New group…, or Ungroup succeeds)_:
   - **`R-4WMYZ` Current:** Summary:
     `The hold ends when the pointer leaves the list or stays completely still over it for 5 seconds; any movement, scrolling included, restarts the 5 seconds (exceptions in R-PC5WR).`
     Detail: `When the hold ends the client shows the authoritative order again.`
   - **`R-4WMYZ` Planned:** Summary:
     `The hold ends when the pointer leaves the list or stays completely still over it for 5 seconds (any movement, scrolling included, restarts the 5 seconds; exceptions in R-PC5WR), or when this window completes a menu group move (Remove from group and Global pins included), New group or Ungroup.`
     Detail:
     `When the hold ends the client shows the authoritative order again. Completing one of this window's own menu group moves, New group or Ungroup ends the hold at once on the helm's reply (which follows its pushed update, R-6XCCZ), even while a menu, a naming dialog or a sweep is open (R-PC5WR covers only the pointer leaving or staying still), so the updated layout draws immediately, and the next pointer activity starts a fresh hold.`
     Add the new tests to `enforced_by`.
   - **`R-4M6RN` Current:** Summary unchanged. Detail:
     `These are membership and pin or unpin changes other than this window's own cross-area drag; when the hold ends the rows take their proper places.`
   - **`R-4M6RN` Planned:** Detail:
     `These are membership and pin or unpin changes other than this window's own cross-area drag (R-3ZX81) and the menu group moves, New group and Ungroup actions that end the hold (R-4WMYZ); when the hold ends the rows take their proper places.`
   - **`R-F23P4` Current:** Detail last sentence: `Other membership changes keep their held slots.`
   - **`R-F23P4` Planned:** Detail last sentence:
     `Other membership changes keep their held slots until the hold ends (this window's own menu group moves, New group and Ungroup end the hold on reply per R-4WMYZ).`
   - **`spec-lore/HISTORY.md` Planned** (under `## Maintainer-confirmed decisions`, `R-SMCM7`; current: no entry):
     `- 2026-12-29 (R-4WMYZ, R-4M6RN, R-F23P4): the maintainer chose to end the pointer order hold when this window's own menu group move, New group… or Ungroup succeeds, rather than keep the hold and move the held rows in place, so the result shows at once; source: planning question menu-group-changes-hold-behavior of plan session-list-nav-switcher.`

7. **`R-E517W`** (`CONTRACT/session-list.md`, PR 3) — _follows directly from settled behavior_:
   - **Current:** Summary:
     `Restart/Replace rows show the ordinary progress and refusals, a Replace's YOLO question asks on its row (the open session's moves as R-1QBY8 says while that row is not listed), and a keyboard press that asks nothing moves focus to the marked count (focus after a question: R-0Q647, R-WDCMN).`
   - **Planned:** Summary:
     `A Restart/Replace row queued behind its host's other rows says **Waiting to restart** or **Waiting to replace**, as do the open session's header and recovery card, until its request is sent; from then on it shows the ordinary progress and refusals. A Replace's YOLO question asks on its row (the open session's moves as R-1QBY8 says while that row is not listed), and a keyboard press that asks nothing moves focus to the marked count (focus after a question: R-0Q647, R-WDCMN).`
     Detail: add that the waiting line has no spinner or elapsed time, and add the new tests to `enforced_by`.

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): **No.** Pure desktop GUI changes; no helm–supervisor messages, framing, hello, grid,
    direct-agent stream, or stored launch format changes.
  - `R-6D400` (terminal and agent host wire): **No.** No terminal-host or agent-host wire frames, tags, replay, or
    checkpoints touched.
  - `R-RDJKN` (release site and web): **No.** No fetches from `get.farhelm.io` or `farhelm.io`, and no feedback endpoint
    changes.
  - `R-ZM4W8` (persisted state): **No.** No database schema, state-directory layout, file format, or persisted default
    changes; filters, scroll position, order hold, and bulk queues are transient UI-session state.
  - `R-QMPWJ` (running sessions): **No.** No session creation/adoption/resume paths, checkpoints, or older-Farhelm
    compatibility paths change.
  - `R-C5698` (installer and updater layout): **No.** No installer, updater, uninstall, or Mac bundle layout changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Wire/protocol/persisted format or default visible to older/newer components: **No.**
  - What survives a restart of helm, supervisor, or desktop app, or what a running session needs after an update:
    **No.**
  - Installer/updater layout, Mac bundle, or release site: **No.**
  - CLI surface agents are taught or what an agent sees in its terminal: **No.**
  - Outbound connection, credential flow, trust decision, or destructive action: **No** (no new destructive actions or
    weakened consent guards; bulk Restart/Replace consent and guards remain untouched).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **No** (bulk-queued status is tagged at
    `bulk::hold`, never by testing harness kind).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - Scroll reset and quick-switcher search are synchronous local UI state with no overlap.
  - Filter widening on a navigating New/Clone launch uses the existing ordered UI-channel session query
    (`PUT /ui/session-query`, `R-RQCY2`) after the launch has already completed; the non-navigating Started pill stays
    display-only and click-through (`R-FQ0R9`).
  - Menu group moves and Ungroup already close the menu and mark the session/group `OpKey` busy until the helm replies,
    and `New group…` is already modal and blocks dismissal while saving; ending the display hold runs inside existing
    completion callbacks with no new overlap machinery.
  - Bulk Restart/Replace per-host pacing (`R-YRP81`) is an explicitly specified multi-session long-running queue; this
    plan only tags and displays existing bulk-queued holds without adding overlap or cancellation machinery.

### Execution-time spec-compliance review

Per `plans/.agents/executing.md`, "Executing one plan", step 11, run one whole-stack spec-compliance review once the
stack is complete (never per PR), and apply `.agents/spec-compliance-review.md`, "Repeating a review", to any follow-up
fixes. Any rule change not listed under `### Must change` above that meets `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
