# Terminal copy key, selection contrast, and scroll continuity

## Goal

Fix five verified user-experience issues in session terminals across the desktop app as a linear stack of three
reviewable draft PRs on top of `main@origin`:

1. **Linux terminal copy key (`linux-terminal-lacks-copy-key`)**: Bind `Ctrl+Shift+C` on Linux to
   `CopyTerminalSelection` in a focused terminal so pressing the standard Linux terminal copy chord re-copies an active
   local selection (and leaves the clipboard alone when nothing is selected) without sending bytes to the program.
2. **Finished upload leaves viewport and selection alone (`finished-upload-moves-the-view`)**: When an ordinary file,
   image, or pasted-text upload finishes and inserts its host path into a live terminal, do not jump a scrolled-back
   viewport to the bottom and do not clear an active selection or abort an in-progress selection drag. Keep dictated
   voice prompts scrolling to the bottom as before, and keep counting the inserted path as terminal input for `R-D30DP`.
3. **Explain why New terminal is disabled (`new-terminal-wait-unexplained`, narrowed scope)**: Slow-open progress is
   already handled on `main` by `TerminalSet`'s `Opening` placeholder tab (`R-Z6GFB`, `R-8E0C9`, `R-V4P1S`). Fix the
   remaining half: when the `+` (**New terminal**) button in the tab strip is disabled because a session action, inline
   confirmation, or environment change holds the session (`session_list::menu::refused`), replace its enabled hover help
   with an explanation matching the session's sibling top-row buttons.
4. **Visible selection highlight and hovered-link underline on light or reversed cells
   (`selection-invisible-on-light-background`)**: Choose the selection overlay color and hovered-link underline color
   against each cell's resolved background so selections and link underlines stay visible over reversed text and light
   terminal themes without changing how dark-background terminals look.
5. **Preserve scrolled-back reading place (`terminal-forgets-reading-place`)**: When a user scrolls back in primary
   terminal history, keep their reading place across window resizes, text-size steps, history resets (such as palette
   rewrites or lag resets), terminal reconnects, and session switches, while keeping live-following terminals pinned to
   the bottom, landing the main terminal on the live screen after this window's Restart (while shell tabs keep their
   places) and every terminal on the live screen after a window reset, and keeping alternate-screen, file-hover-reset,
   and selection-reset invariants intact.

### Acceptance criteria

1. **PR 1 (`plan/terminal-input-and-scroll/01-copy-key-upload-scroll-and-tab-help`)**:
   - In `crates/gui/farhelm-gui/src/actions.rs`, `TERMINAL_KEYS` binds `CopyTerminalSelection` on Linux to
     `ctrl-shift-c` (`mac: Some("cmd-c")`, `linux: Some("ctrl-shift-c")`, `owner: KeyOwner::Terminal`,
     `bind: Some(bind_copy)`). Pressing `Ctrl+Shift+C` in a focused Linux terminal copies the active local selection,
     leaves the clipboard unchanged when nothing is selected, and sends nothing to the program. Do **not** add terminal
     Copy to `crates/gui/farhelm-gui/src/shortcuts.rs` (`R-8SP9C` deliberately omits terminal copy, paste, select all,
     and paging on both platforms). Update the stale comments in `crates/gui/farhelm-gui/src/actions.rs`,
     `crates/gui/farhelm-gui/src/terminal/attached.rs` (module docs around line 188,
     `"and on a Mac select all and copy, Cmd+A and Cmd+C"`, and `copy_selection` doc around line 5096,
     `"Cmd+C on a Mac"`), and `docs/gpui/parity/terminal.md` (around line 1076) citing the new copy-key rule ID
     (`R-COPY`) instead of restating the rule, and add Linux key-owner and copy-action tests in `actions_tests.rs` and
     `terminal/attached/tests.rs`.
   - In `crates/gui/farhelm-gui/src/terminal/attached.rs`, inside the ordinary-upload branch of
     `AttachedTerminal::attachment_uploaded` (`uploaded.recording().is_none()`, where `unready` is already `None` and
     the path is non-empty), increment `self.user_inputs` and call `self.send(...)` directly with a comment citing
     `R-D30DP` and `R-FSQB0` instead of calling `send_user` (do not add a one-caller wrapper helper), so the path is
     typed without scrolling to the bottom or clearing an active selection/drag while still suppressing automatic
     voice-prompt Enter under `R-D30DP`. Keep dictated recordings (`uploaded.recording().is_some()`) on `send_user`, and
     update `send_user`'s doc comment in `crates/gui/farhelm-gui/src/terminal/attached.rs` (which currently says
     `"Two things leave the view and the selection where they are, and go through send instead"`) to include ordinary
     uploads as the third case, citing `R-FSQB0` and `R-D30DP`. Add tests in
     `crates/gui/farhelm-gui/src/terminal/attachments/tests.rs` covering a finished file upload while scrolled back,
     while text is selected, during an active drag (release still copies), and while a voice recording is in flight.
   - In `crates/gui/farhelm-gui/src/terminal/set.rs`, when `!card` and `session_list::menu::refused(&key, cx)` holds,
     replace the `+` (**New terminal**) button's enabled tooltip with `HoverHelp::tooltip(...)` sourced directly from
     `SessionAvailability::caret_reason` (falling back to `Blocker::Busy.reason()` if the store or session row is
     missing). Do **not** add a new helper in `session_list/availability.rs`, do **not** add a separate
     `OpeningProgress::Pending` tooltip string (the adjacent `Opening` placeholder tab already carries that wording and
     `Blocker::Busy.reason()` is true while opening), keep `menu::refused` as the sole refusal decision (`R-08Z5Q`),
     keep `new_terminal_card_help` unchanged when `card` is true (`R-S4T8H`), keep `open_from_shortcut` silent per
     `R-M0DN7`, keep the enabled tooltip's detached-job and shared-tmux warnings unchanged (`R-91B8Y`, `R-XEDC6`), and
     do **not** add a duplicate wait line in `session_list/outcome.rs`. Add tests in
     `crates/gui/farhelm-gui/src/terminal/set/tests.rs` verifying the disabled hover help during pending lifecycle
     requests, inline questions, and held environment changes, and confirming that an anchored header/row lifecycle
     question leaves New terminal disabled without changing its tooltip (matching `R-C1C20`).
   - Apply PR 1's spec and manifest edits under `## Spec compliance`, `### Must change`:
     - Update `R-C1C20` in `CONTRACT/terminal-tabs.md` (summary, detail, and `enforced_by`).
     - Update `R-FSQB0` in `CONTRACT/attachments.md` (summary and `enforced_by`).
     - Add the new terminal copy-key rule (`R-COPY`, titled `The terminal copy key`, ID minted via
       `python3 -B scripts/spec-for new-id`) to `CONTRACT/terminal-links.md` under "Selection and the clipboard" beside
       `R-TASG4`.
     - Pin the minted `R-COPY` ID in `crates/gui/farhelm-gui/src/focus/CONTRACT.md`'s `implements_rules` (since
       `actions.rs` binds the chord).
   - Delete `review_feedback_queue/recovery-tooltip-shortcut.md` and remove its line from
     `review_feedback_queue/INDEX.md` (settled by the `R-C1C20` summary fix per `review_feedback_queue/AGENTS.md`,
     "Lifecycle").
   - Delete `efforts/user-experience-tweaks/linux-terminal-lacks-copy-key.md`,
     `efforts/user-experience-tweaks/finished-upload-moves-the-view.md`, and
     `efforts/user-experience-tweaks/new-terminal-wait-unexplained.md`, remove their entries from
     `efforts/user-experience-tweaks/INDEX.md` (updating its section counts), and add a changelog fragment under
     `releasing/changelog.d/`.

2. **PR 2 (`plan/terminal-input-and-scroll/02-selection-and-link-contrast`)**:
   - In `crates/gui/farhelm-grid-model/src/colors.rs` (keeping zero palette constants in `colors.rs` per `R-5XHEA`), add
     one pure helper `contrasting_ink(bg: Rgb, light: Rgb, dark: Rgb) -> Rgb` (reusing WCAG `contrast`) that returns
     whichever of the caller's `light` or `dark` ink has higher contrast against `bg`.
   - In `crates/gui/farhelm-gui/src/terminal.rs`:
     - Add one private span-partition helper on `TerminalElement` that splits a row's column range into contiguous spans
       grouped by resolved cell background (using each row's shaped `PaintRun` backgrounds and the default background
       from `style::defaults(self.state)` for uncovered columns).
     - Update `TerminalElement::paint_selection` to use the shared span-partition helper and pick each span's overlay
       color via `colors::contrasting_ink` against the fixed theme pair `(TERMINAL.foreground, TERMINAL.background)` (so
       dark-background terminals keep their exact current appearance, light/reversed cells get a dark overlay, and a
       program changing OSC 10/11 default foreground does not tint selection highlights).
     - Update `TerminalElement::paint_link_underline` to use the same shared span-partition helper and draw each span in
       whichever of the terminal's default foreground and default background (`style::defaults(self.state)`) contrasts
       more with that cell's background via `colors::contrasting_ink`. Dark-background cells keep today's white
       underline (including on colored links), and light or reversed cells get a dark underline. Preserve all `R-BTRYC`,
       `R-Z9B69`, `R-0E2HJ`, and `R-V6974` underline-stretch and hidden-text rules unchanged.
   - Add unit tests in `crates/gui/farhelm-grid-model/src/colors.rs` and `crates/gui/farhelm-gui/src/terminal/tests.rs`
     verifying contrast on dark, reversed/white, light ANSI, and mixed multi-run rows (including colored links on dark
     backgrounds keeping the default foreground underline). Run the GUI golden check and inspect/update goldens only if
     an intended rendered scene changed.
   - Delete `efforts/user-experience-tweaks/selection-invisible-on-light-background.md`, remove its entry from
     `efforts/user-experience-tweaks/INDEX.md` (updating its section count), and add a changelog fragment under
     `releasing/changelog.d/`.

3. **PR 3 (`plan/terminal-input-and-scroll/03-preserve-terminal-reading-place`)**:
   - In `crates/gui/farhelm-grid-model/src/viewport.rs` (and `crates/gui/farhelm-grid-model/src/lib.rs`):
     - In `Viewport::synchronize`, stop clearing `self.anchor` on `damage.size` so a scrolled-back viewport stays
       anchored during resize drags and the supervisor's settle window (250 ms – 2 s) rather than jumping to the bottom
       and back; keep clearing `self.anchor` on `damage.history_reset` and `self.alternate != alternate`, and keep
       clearing `self.selection` on `damage.size`, `damage.history_reset`, and alt-screen transitions in
       `TerminalView::apply` so stale coordinates never corrupt copies.
     - Add a pure, fixed-size `ReadingPlace` type (no `Oldest` variant — top is `logical_index: 0` — and no raw terminal
       text stored, so per-entry memory is bounded to tens of bytes regardless of logical-line length and never logged
       per `R-688BZ` and `R-VVQ91`) capturing:
       - `logical_index`: 0-based index of the top visible logical line from the oldest retained logical line,
       - `cell_offset`: column/cell offset of the top visible wrapped row within that logical line, measured using
         `GridRow::text_columns` so offsets remain comparable across rewraps,
       - fixed-size fingerprints (hashes) of that logical line's unwrapped text and of a few following logical lines
         (computed by reusing `GridModel::line_range` and `selection_text` / wide-wrap padding handling per `R-ZNM9G`
         rather than writing a second unwrapping routine).
     - Capture `ReadingPlace` **only before `HistoryReset`** (not before `Hello` or a size-changing `Frame`), and **only
       when no pending `ReadingPlace` is already waiting to resolve** so an unresolved place survives consecutive resets
       (such as a layout change during catch-up or a multi-step drag).
     - Resolve a pending `ReadingPlace` across incoming history chunks (both `ReplayComplete` and live multi-chunk
       `HistoryReset` resends, which arrive oldest-first with no end marker per `R-8P5PE`):
       - Wait until `logical_index` and its following-line context have arrived (or until `ReplayComplete` or a live
         `Frame` with `shift > 0`, which proves no history is owed).
       - Check `logical_index` first (succeeds immediately on non-evicting resizes, text-size steps, and palette resets
         per `R-1Q9ZE`, even on blank or repeated lines).
       - If the fingerprint at `logical_index` does not match, search backward toward older lines (`0..logical_index`),
         since eviction can only lower the index, preferring a full line + following-lines match and falling back to a
         line-only match.
       - If history finishes arriving and nothing matches, drop the pending place. At `ReplayComplete` (when no further
         reset intervenes), first settle at `logical_index` clamped into retained history, or follow if history is
         empty. At a live `Frame` with `shift > 0`, leave the view following. The lines that frame scrolled off are
         already in history by then, so clamping would pull the view off the live screen, for example after `CSI 3 J`.
     - Cancel any pending restore immediately on manual scroll (`scroll_to`, `scroll_lines`), `follow()`, user input, or
       alternate-screen entry (`R-DQE5Y`). Keep live-following terminals following the bottom and preserve ended
       full-screen retained frames (`R-7BF1B`, `R-1G35Z`).
   - In `crates/gui/farhelm-gui/src/terminal.rs`:
     - In `TerminalView::apply`, capture the reading place before applying `HistoryReset` (when not following and no
       restore is already pending), attempt resolution as history chunks and frames arrive, keep `self.selection`
       cleared on `damage.size`, `damage.history_reset`, and alt-screen transitions, and ensure every viewport move from
       a restore withdraws the paint record, refreshes the hovered link, and notifies (`R-ESYF1`, `R-HVC9C`, `R-WZMRH`).
     - A history reset ends the current file hover even when the restored view shows an equal link at the same line
       numbers, so the replacement is checked afresh and the old check's late answer changes nothing (`R-7V1TS`).
   - In `crates/gui/farhelm-gui/src/terminal/attached.rs`, `crates/gui/farhelm-gui/src/terminal/set.rs`, and
     `crates/gui/farhelm-gui/src/session_pane.rs`:
     - Keep remembered reading places under the UI-session owner (for example via `PerSession<ReadingPlaces>`, never an
       app-wide global like `ShownTerminals`) so a window reset or displacement drops all remembered places (`R-PFA82`,
       `R-KD04V`, `R-TQH4R`). Key entries by `(session_key, tab_id: Option<String>)` using the full session reference
       (`R-B37QE`), with a simple bounded cap (e.g. 256 entries, simple eviction without recency-tracking overhead).
       Never log reading-place content (`R-688BZ`, `R-VVQ91`).
     - **Save in one place**: save each terminal's reading place in `TerminalSet::leave_session` only (not `park`, which
       also runs from `agent_ended`). Leaving before a terminal has completed its initial replay, while a remembered
       restore is still pending, or after an initial attach was cut off partway must **keep** the existing saved entry
       rather than erasing it. Only a live terminal that is following with no pending restore removes its entry.
     - **Restore in one place**: in `AttachedTerminal::replay_complete`, carry the replaced `committed` view's reading
       place if present (so local wheel scrolling done while disconnected on a dimmed terminal counts per `R-WHJ9X` /
       `R-VW7J4`), otherwise take the saved entry from the UI-session `ReadingPlaces` map and install it as a pending
       restore on the new view. Reconnect and session switch share this single path.
     - **Session Restart from this window**: when this window initiates a Restart on a session, explicitly record that
       Restart for its reattach (do **not** infer it from `Hold::ReconnectCard`, which also covers Suspend, or from
       `recovery_held`, which clears on a failed attempt), leave shell tabs untouched per `R-RS0C3`, and land the
       restarted main terminal on the live bottom screen (`R-YHMHC`, `R-TK73X`). If the Restart is not sent, or is
       refused before the main terminal reattaches, clear the record and keep the saved place (`R-J75PP`). Delete the
       saved place for the main terminal only when a reattach uses the record or the Restart succeeds.
   - Update stale docs/comments that say a reset or resize drops the scroll position in
     `crates/gui/farhelm-grid-model/src/viewport.rs`, `crates/gui/farhelm-grid-model/src/lib.rs` (around `HistoryLine`,
     line 174), and `crates/gui/farhelm-gui/src/terminal.rs` (`TerminalView` `"Scrollback"` doc around line 359, plus
     `sync` and `selection` docs), citing the new rule ID (`R-NEW`) instead of restating the rule; also update the entry
     for `a_pending_history_check_is_not_used_after_a_same_number_same_text_reset` in `docs/gpui/parity/terminal.md`
     (around line 226).
   - Apply PR 3's spec and manifest edits under `## Spec compliance`, `### Must change`:
     - Add the new reading-place rule (`R-NEW`, ID minted via `python3 -B scripts/spec-for new-id`) to
       `CONTRACT/terminal-core.md` under "What a terminal keeps" after `R-1Q9ZE`.
     - Update `R-X2Z4P` in `CONTRACT/terminal-core.md` (summary citing `R-NEW`, and `enforced_by`).
     - Update `R-7V1TS` in `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (summary, detail, and `enforced_by`).
     - Pin `R-NEW` in `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`'s `implements_rules`.
     - Leave `R-RSRBF` in `CONTRACT/session-view.md` unchanged.
   - Update existing test `viewport_resets_on_relayout_and_hides_primary_history_on_alt_screen` in
     `crates/gui/farhelm-grid-model/tests/model.rs`, update
     `a_pending_history_check_is_not_used_after_a_same_number_same_text_reset` (and its NOTE) in
     `crates/gui/farhelm-gui/src/terminal/files/tests.rs` to assert that the old check is abandoned and the replacement
     checked afresh while the view keeps its reading place (`R-7V1TS`), and add unit and GUI tests in
     `crates/gui/farhelm-grid-model/tests/model.rs`, `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`, and
     `crates/gui/farhelm-gui/src/terminal/set/tests.rs` (and/or `session_pane/tests.rs`) covering: width-change rewrap,
     text-size step, height resize (including keeping anchor across `damage.size` before `HistoryReset`),
     palette/eviction `HistoryReset`, multi-chunk live history resend, a reset plus its history and restore arriving in
     one `TerminalView::apply` batch, `CSI 3 J` / `Frame { shift > 0 }` dropping an unmatched pending restore and
     keeping the view following with history **not** empty, duplicate-line disambiguation, scrolled-to-top
     (`logical_index: 0` / notice), evicted-line fallback on the reattach path, very long logical line staying bounded
     in memory, manual scroll/input cancelling pending restore, reconnect (including wheel scrolling done while
     disconnected), session switch (main and shell tabs), early departure before replay finishes (main and shell tabs),
     cut-off first replay, Restart from this window landing the main terminal on the live screen while a shell tab keeps
     its place, a refused Restart keeping the reading place across a later reconnect and for a session not being viewed
     (`R-J75PP`), and window reset dropping previously saved places.
   - Delete `efforts/user-experience-tweaks/terminal-forgets-reading-place.md`, remove its entry from
     `efforts/user-experience-tweaks/INDEX.md` (updating its section count), remove this plan's `TODO.md` entry, and add
     a changelog fragment under `releasing/changelog.d/`.

4. All planned tests, `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
   `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
   `python3 releasing/check-changelog.py format`, `dprint check`, `python3 -B scripts/todo-picker.py check`, the per-PR
   `opus` (`high`) code reviews, the step 11 whole-stack spec-compliance review, and the step 11 holistic user-facing
   text review pass.

## Decisions already made

- **Scope from triage**: Keep all five findings focused and unambiguous. Drop out-of-scope polish (do not redesign
  terminal theming, do not add terminal search, do not change Keyboard shortcuts membership under `R-8SP9C`, and do not
  add a second tab-open progress surface in `session_list/outcome.rs` since `TerminalSet`'s `Opening` placeholder tab
  already handles slow tab opens on `main`). Follow the Product Council principles where relevant.
- **No-workhorse mode**: Explicitly chosen. Do not use `scode-galaxy-brain` or `scode-model-routing`; stop
  `scode-galaxy-brain` if already active.
- **Per-PR review gate**: Option 1 — a single fresh-context agent with the general charter on **`opus` at `high`
  effort** before finishing each PR.
- **Release note**: `No release note needed.` (settled).
- **Effort brief discipline**: This is an ordinary code plan linked to `efforts/user-experience-tweaks.md`. Leave the
  brief itself (`efforts/user-experience-tweaks.md`) untouched for plan review: do **not** edit `Status:`, direction,
  existing decisions, `## Review of ...`, or file new TODOs. Reassess the effort and recommend next steps in the
  delivery report (`plans/.agents/executing.md`, step 11).
- **Docs boundary**: Do **not** edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Add a brief factual note in
  `website/docs-notes.d/` if helpful for the next docs refresh (for example noting that Linux now binds `Ctrl+Shift+C`
  for terminal copy and that terminals keep their scroll position). Internal parity notes such as
  `docs/gpui/parity/terminal.md` are updated directly where they become false.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions**: The five triaged findings from `efforts/user-experience-tweaks/`
  (`linux-terminal-lacks-copy-key.md`, `selection-invisible-on-light-background.md`,
  `finished-upload-moves-the-view.md`, `new-terminal-wait-unexplained.md` narrowed to disabled `+` hover help, and
  `terminal-forgets-reading-place.md`), plus `review_feedback_queue/recovery-tooltip-shortcut.md` (settled by PR 1's
  `R-C1C20` summary fix), and the settled planning decisions above (focused scope, no-workhorse mode, `opus` `high`
  review gate, `No release note needed.`).
- **Binding repository constraints**:
  - `CONTRACT/desktop-chrome-and-ui.md` (`R-8SP9C`, `R-4J7VJ`, `R-M5CSB`)
  - `CONTRACT/terminal-core.md` (`R-J1KKS`, `R-GC548`, `R-8DYB5`, `R-1G35Z`, `R-WQ1JJ`, `R-7BF1B`, `R-DQE5Y`, `R-1Q9ZE`,
    `R-6F2BJ`, `R-688BZ`, `R-1S5V7`, `R-RVW58`, `R-QT6HH`, `R-CAP7W`, `R-X2Z4P`, plus new `R-NEW`)
  - `CONTRACT/terminal-links.md` (`R-D132T`, `R-VW7J4`, `R-TASG4`, `R-BDRZG`, `R-3FK26`, `R-5QGED`, `R-BTRYC`,
    `R-Z9B69`, `R-0E2HJ`, plus new `R-COPY`)
  - `CONTRACT/terminal-tabs.md` (`R-Z6GFB`, `R-C1C20`, `R-M0DN7`, `R-91B8Y`, `R-XEDC6`)
  - `CONTRACT/session-view.md` (`R-5H8MK`, `R-S4T8H`, `R-WHJ9X`, `R-58N4A`, `R-48MNQ`, `R-0BN45`, `R-RSRBF`, `R-KXZG3`)
  - `CONTRACT/attachments.md` (`R-PGWZB`, `R-FSQB0`, `R-DYVZK`, `R-KAMR0`)
  - `CONTRACT/voice-dictation.md` (`R-D30DP`, `R-MC1DX`)
  - `CONTRACT/sessions-lifecycle.md` (`R-DEXZZ`)
  - `CONTRACT/sessions-restart.md` (`R-YHMHC`, `R-TK73X`, `R-RS0C3`)
  - `CONTRACT/helm-connection.md` (`R-KD04V`, `R-TQH4R`)
  - `CONTRACT/session-identity.md` (`R-B37QE`)
  - `CONTRACT/keyboard-focus.md` (`R-8E0C9`, `R-V4P1S`, `R-Y35VV`, `R-R6TZG`)
  - `CONTRACT/global.md` (`R-KJ5VF`, `R-VVQ91`)
  - `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-R3P45`, `R-834EB`, `R-17VXP`) and `INTERNALS.md` (`R-RP3S2`)
  - `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-PFA82`)
  - `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-08Z5Q`)
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-NJES0`, `R-KB6F9`)
  - `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (`R-WZMRH`) and `INTERNALS.md` (`R-7V1TS`, `R-HVC9C`, `R-ESYF1`,
    `R-DVRZ1`, `R-NQFDG`, `R-Z88Y9`, `R-6YTCT`)
  - `crates/gui/farhelm-grid-model/CONTRACT.md` (`R-V6974`) and `crates/gui/INTERNALS.md` (`R-Q6PFX`)
  - `crates/farhelm-proto/src/grid/CONTRACT.md` (`R-ZNM9G`)
  - `crates/farhelm-terminal-emulator/CONTRACT.md` (`R-9066H`) and `INTERNALS.md` (`R-5XHEA`)
  - `crates/farhelm-supervisor/src/grid/CONTRACT.md` (`R-7MX1P`, `R-8P5PE`)
  - `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (`R-J75PP`)
  - `INTERNALS.md` (`R-SDPP7`, `R-48XTJ`, `R-WT484`)
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation";
    `review_feedback_queue/AGENTS.md`, "Lifecycle"; and `website/AGENTS.md`, "Regular changes do not edit docs pages".
- **Planner-proposed implementation choices**:
  - Slicing the work into three independent, reviewable PRs (PR 1: small input/upload/tooltip fixes; PR 2: selection and
    link-underline contrast; PR 3: reading-place preservation across all four routes).
  - Representing `ReadingPlace` in `farhelm-grid-model` with oldest-indexed `logical_index` + `cell_offset` + fixed-size
    fingerprints (line hash + short following-lines fingerprint) rather than raw text or distance from bottom, so
    per-entry memory stays tiny and live chunked resends resolve deterministically without an end marker.
  - Bounding the UI-session `ReadingPlaces` map (256 entries, simple eviction without recency tracking) to keep memory
    strictly bounded in long UI sessions.

### Existing mechanisms reused and generalized

- **`TERMINAL_KEYS` and `bind_copy`** (`crates/gui/farhelm-gui/src/actions.rs`): Reuse the existing
  `CopyTerminalSelection` row and `AttachedTerminal::copy_selection` handler; only populate
  `linux: Some("ctrl-shift-c")` (which is already in `farhelm_proto::voice::RESERVED_VOICE_SHORTCUTS`).
- **`AttachedTerminal::send`** (`crates/gui/farhelm-gui/src/terminal/attached.rs`): Reuse the existing
  non-scrolling/non-clearing send path directly inside `attachment_uploaded` (incrementing `self.user_inputs` for
  `R-D30DP`, with no wrapper helper).
- **`TerminalSet`'s `Opening` placeholder tab** (`crates/gui/farhelm-gui/src/terminal/set.rs`) and
  **`SessionAvailability::caret_reason`** (`crates/gui/farhelm-gui/src/session_list/availability.rs`): Reuse the
  existing `Opening` placeholder for slow opens and call `SessionAvailability::caret_reason` directly (falling back to
  `Blocker::Busy.reason()`) for the disabled `+` button tooltip so it stays consistent with sibling header buttons
  without adding any new helper in `availability.rs`.
- **`colors::contrast` and `TerminalElement`'s shaped `PaintRun`s** (`crates/gui/farhelm-grid-model/src/colors.rs`,
  `crates/gui/farhelm-gui/src/terminal.rs`): Reuse existing WCAG contrast math via one caller-supplied-ink helper (no
  palette constants in `colors.rs`, `R-5XHEA`) and one shared row-span background partition helper on `TerminalElement`
  for both selection overlays and link underlines.
- **`GridModel::line_range`, `selection_text`, `GridRow::text_columns`, `Viewport`, and `PerSession`**
  (`crates/gui/farhelm-grid-model/src/{lib,viewport}.rs`, `crates/gui/farhelm-gui/src/session.rs`): Reuse the grid
  model's existing logical-line unwrapping and column-width logic inside `farhelm-grid-model` (`R-Q6PFX`, `R-ZNM9G`) and
  store remembered reading places under the UI-session owner (`PerSession`, not an app-wide global like
  `ShownTerminals`) so window resets drop them cleanly (`R-PFA82`, `R-KD04V`, `R-TQH4R`).

### PR slicing (3 PRs, linear stack)

1. **PR 1 (`plan/terminal-input-and-scroll/01-copy-key-upload-scroll-and-tab-help`)**:
   - `crates/gui/farhelm-gui/src/actions.rs`, `crates/gui/farhelm-gui/src/actions_tests.rs`,
     `docs/gpui/parity/terminal.md`: Linux `ctrl-shift-c` copy key on `TERMINAL_KEYS` and stale-comment updates.
   - `crates/gui/farhelm-gui/src/terminal/attached.rs`, `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`,
     `crates/gui/farhelm-gui/src/terminal/attachments/tests.rs`: Ordinary upload completion increments `user_inputs`
     (`R-D30DP`) and calls `send` directly without scrolling or clearing selection/drag; update `send_user`, module, and
     `copy_selection` doc comments; Linux copy action test.
   - `crates/gui/farhelm-gui/src/terminal/set.rs`, `crates/gui/farhelm-gui/src/terminal/set/tests.rs`: Disabled `+`
     button hover help reusing `SessionAvailability::caret_reason` when `menu::refused` holds.
   - Spec and manifest edits: `CONTRACT/terminal-tabs.md` (`R-C1C20`), `CONTRACT/attachments.md` (`R-FSQB0`),
     `CONTRACT/terminal-links.md` (new `R-COPY` rule), and `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (pin `R-COPY`
     in `implements_rules`).
   - Remove `review_feedback_queue/recovery-tooltip-shortcut.md` and its `review_feedback_queue/INDEX.md` line; remove
     the three resolved finding files from `efforts/user-experience-tweaks/` and their `INDEX.md` lines; add a changelog
     fragment.

2. **PR 2 (`plan/terminal-input-and-scroll/02-selection-and-link-contrast`)**:
   - `crates/gui/farhelm-grid-model/src/colors.rs`: Pure `contrasting_ink(bg, light, dark)` helper reusing `contrast`
     with no embedded palette values (`R-5XHEA`).
   - `crates/gui/farhelm-gui/src/terminal.rs`, `crates/gui/farhelm-gui/src/terminal/tests.rs`: One shared row-span
     background partition helper on `TerminalElement`, used by `paint_selection` with
     `(TERMINAL.foreground, TERMINAL.background)` and by `paint_link_underline` with `style::defaults(self.state)`'s
     `(fg, bg)`.
   - Verify GUI goldens (`scripts/check-gui-goldens.py`) and update only if an intended scene changed.
   - Remove `efforts/user-experience-tweaks/selection-invisible-on-light-background.md` and its `INDEX.md` line; add a
     changelog fragment.

3. **PR 3 (`plan/terminal-input-and-scroll/03-preserve-terminal-reading-place`)**:
   - `crates/gui/farhelm-grid-model/src/viewport.rs`, `crates/gui/farhelm-grid-model/src/lib.rs`,
     `crates/gui/farhelm-grid-model/tests/model.rs`: Keep `Viewport` anchor across `damage.size`; add fixed-size
     oldest-indexed `ReadingPlace` capture (before `HistoryReset` when no restore is pending) and chunk-safe resolution
     (clamping at `ReplayComplete` and leaving the view following at a live `Frame { shift > 0 }`), reusing `line_range`
     / `selection_text` / `text_columns`; update `viewport_resets_on_relayout_and_hides_primary_history_on_alt_screen`
     and stale docs.
   - `crates/gui/farhelm-gui/src/terminal.rs`, `crates/gui/farhelm-gui/src/terminal/files/tests.rs`,
     `docs/gpui/parity/terminal.md`: Hook `HistoryReset` capture and chunk/frame resolution in `TerminalView::apply`,
     keep selection cleared on `damage.size`/`history_reset`/alt-screen, end the current file hover on a history reset
     even when an equal link returns at the same line numbers (`R-7V1TS`), ensure viewport moves withdraw the paint
     record, refresh hovered links, and notify (`R-ESYF1`, `R-HVC9C`, `R-WZMRH`), update
     `a_pending_history_check_is_not_used_after_a_same_number_same_text_reset` and its NOTE and parity entry, and update
     stale `TerminalView` (`"Scrollback"`, `sync`, `selection`) docs.
   - `crates/gui/farhelm-gui/src/terminal/attached.rs`, `crates/gui/farhelm-gui/src/terminal/set.rs`,
     `crates/gui/farhelm-gui/src/session_pane.rs`, `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`,
     `crates/gui/farhelm-gui/src/terminal/set/tests.rs`: UI-session-owned `ReadingPlaces` map (`PerSession`, dropped on
     window reset), save in `TerminalSet::leave_session` only (preserving saved entries on early departure / cut-off
     replay), restore in `AttachedTerminal::replay_complete` (from replaced `committed` view or map), and drop/skip
     restore for a session's main terminal on this window's Restart while leaving shell tabs untouched and keeping the
     saved place (clearing the Restart record) if a Restart is not sent or is refused before reattach (`R-J75PP`).
   - Spec and manifest updates: new `R-NEW` rule and `R-X2Z4P` update in `CONTRACT/terminal-core.md`, `R-7V1TS` update
     in `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, plus `R-NEW` pinned in
     `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`'s `implements_rules` (`CONTRACT/session-view.md` unchanged).
   - Remove `efforts/user-experience-tweaks/terminal-forgets-reading-place.md`, its `INDEX.md` line, and this plan's
     `TODO.md` entry; add a changelog fragment.

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`plans/.agents/outside-files.md`, "The maintainer's settings" (run slow builds and tests on the configured SSH test
worker or boat):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- Focused Rust tests via `python3 scripts/record-test-run.py` covering `farhelm-grid-model` and `farhelm-gui`
  (`actions_tests::`, `terminal::`, `session_pane::`, `desktop::tests::`, `shortcuts::tests::`).
- GUI golden verification (`scripts/check-gui-goldens.py`, especially after PR 2; update goldens per `plans/AGENTS.md`
  only if an intended scene changed).
- `python -B scripts/check-test-sleeps.py` with the isolated interpreter per `docs/test-sleep-check.md` (Rust tests
  changed).
- `python3 -B scripts/spec-for check`
- `python3 -B scripts/todo-picker.py check`
- `python3 releasing/check-changelog.py format`
- `dprint check` on touched Markdown/JSON files.

## Scope reassessment

Before implementing any substantial departure from the outline above — or if repeated corrective reviews hit the same
component — run a fresh-context review at the executing agent's own model and effort with this exact charter:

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

Supply the original request, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). Signals include a new wire/protocol field, a
new persistent storage format, a new background task/cache, or a generalization the outline did not plan. A close
reuse-versus-duplication call that stays within agreed scope is a routine fork: decide it after reassessment and log it
as `DECISION`. Keep any same-model sub-agents on bounded units inside the outline; if a sub-agent discovers an
unapproved new mechanism mid-unit, it leaves that part unimplemented and reports the dependency back honestly.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`.
The checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file
counts as well as a `.git` directory; never fall back to an enclosing checkout if the nearest one fails). A checkout
matches when any of its remotes points at `scode/farhelm` (compared by host, owner, and name; SSH and HTTPS match, with
or without `.git`).

Before doing anything else — before touching any record or log — confirm that the nearest checkout matches
`scode/farhelm`. If it does not, stop immediately, write nothing (no log), and tell the caller to start from a checkout
of `scode/farhelm`. Every project file path in this goal file is relative to the executing checkout's root.

## Resume protocol

The working log is the plan's record `plan/terminal-input-and-scroll` (`log.md` in the directory printed by
`cargo xtask records path plan/terminal-input-and-scroll`, per `plans/.agents/outside-files.md`, "Files outside the
repository"), never a file beside the checkout.

Right after confirming the checkout and opening the claimed record (`plans/.agents/executing.md`, "Executing one plan",
steps 5–7), invoke the `agent-resumeable` skill with the resolved `log.md` path. If `log.md` already exists or open
`plan/terminal-input-and-scroll/*` PRs exist, read the entire log and reconcile it against GitHub and VCS state
(including step 7's fresh-context resume check sub-agent) before continuing; never start over and never inspect another
holder's checkout or scratch directory (handoff notes live in the record's `notes/` directory). If neither exists, this
is a fresh start.

## Execution mode

Explicit **no-workhorse** mode. Do not send any unit of your own decomposition to a weaker model or a lower effort than
your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because
no-workhorse mode was explicitly chosen, if `scode-galaxy-brain` is already active when this run starts, this goal file
is the express instruction to stop it.

Sub-agents at your own model and effort are allowed at your judgment when likely to finish sooner without costing
quality (for example, parallel read-only checks or isolated implementation splits in separate worktrees or jj workspaces
that you merge back; you still own the `jjstack` stack and every PR). Launch sub-agents natively when available, or
through `scode-harness-shellout` when a required model is unavailable natively.

The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
questions and delivery reports, whole-stack spec-compliance review, and the user-facing text review), the per-PR review
gate (which keeps its demanded model and effort), and scope reassessment (at your own model and effort) are required and
exempt from any delegation ban.

## PR discipline

Build a linear stack of three reviewable draft PRs using the `jjstack` skill. Set up the stack base per
`plans/.agents/executing.md`, "Executing one plan", step 6 (`main@origin` on a fresh start, or the plan's own open PRs
rebased once onto `main@origin` on resume; never another plan's PRs; never rebase mid-stack or before delivery per steps
6, 8, and 11).

Name bookmarks `plan/terminal-input-and-scroll/<nn>-<short-name>` (matching the PR slicing above). PRs stay drafts;
never mark a PR ready and never merge. If a PR in the stack (including one pushed by an earlier run) needs correction,
restructure that PR in place rather than stacking a fixup PR on top, and avoid churn across PRs. Follow `AGENTS.md`,
"Conventional Commits" and "Changelog fragments". Never edit `plans/`, `efforts/user-experience-tweaks.md`,
`website/src/content/docs/`, or `scripts/docs-shots/`. Before every push, follow `plans/.agents/executing.md`, step 9
(confirm your claim id via `queue status`, push records before pushing the bookmark, and log pushed commits).

## Review gate

Before finishing any PR in the stack, delegate an independent review of that PR's changes to a **single fresh-context
agent on `opus` at `high` effort** (Option 1 — explicit demand). Launch natively if your harness supports `opus` at
`high` effort natively, or through `scode-harness-shellout` otherwise; `scode-harness-shellout` owns the launch
mechanics (do not invent an ad-hoc shell command).

Pass the reviewer:

- the executing checkout's root (filled in at run time),
- the commit range or bookmark to review,
- the relevant goal, settled decisions, and acceptance criteria,
- the private output file path in your scratch directory where findings go,
- the full verbatim text of `.agents/test-authoring.md` whenever the PR changes tests or test fixtures (`AGENTS.md`,
  "Tests and validation"), and
- this complete review charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the supplied private file,
> most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address what the reviewer finds before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do
**not** commission a per-PR spec-compliance review or per-PR user-facing text review; run the whole-stack
spec-compliance review once at step 11, followed by one holistic user-facing text review (`gemini-4-neon` at `high`
effort via Antigravity per `.agents/user-facing-text-review.md`) because PR 1 adds/changes disabled hover text on the
New terminal button.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run. Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with
`realpath` at run time so every harness runs the same file.

- **Status file**: `farhelm-plan-terminal-input-and-scroll-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/terminal-input-and-scroll`
  record directory.
- **Watched paths** (each passed to `sample` as `--path`): the root of the executing checkout, the home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler with it added). Interval: 60 seconds, with
  the script's default alert levels (filesystem under 5 GiB free, or under a quarter of its size for one smaller than 20
  GiB, or under 10% free while under 20 GiB; memory including any cgroup limit under 10% available while under 4 GiB).
- **Verification**: In each session before starting the real monitors, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler
  killed via the `pid` in its status file reports an exit; and a sampler with `--stall-after 2` watched by its own
  observer armed first produces `STALE` within two intervals of the missed sample. Stop the throwaway runs afterward.
- **Claude Code**: Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at maximum timeout (30 minutes). Keep
  the two in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `check`.
- **Codex**: Arm `watchdog observe --status <file> --exit-on-event` first, then
  `watchdog sample --status <file> --path <dir>...`, as two separate runs via `skillette-codex-wake-on-exit` (load
  `skillette` and follow that entry), then run `check`. On an observer callback (exit 10), acknowledge it, arm a fresh
  observer (and on `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm
  a new sampler), then run `check` and act.
- **Acting on it**: On `ALERT`, `WORSE`, or a failing `check`, stop launching new delegates, remove gated worktrees and
  build caches you own, wait for or kill the delegate most likely responsible, and resume launches only once `check`
  passes again; if nothing you own can free enough, log a blocker and keep launches paused. On `STALE`, `ERROR`, a
  monitor exit, or `check` failing on heartbeat age or an unreadable source, pause launches until monitoring is restored
  and `check` passes (stopping any hung sampler first so two never write the same status file); if a sampler dies again
  before writing a sample or stays unreadable, log a blocker and keep launches paused. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback**: If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `check` before launches and at boundaries (never poll on a timer or lengthen the interval). If
  `deno` is absent, there is no watchdog and launches stay paused until it is installed.
- **Lifecycle**: Record monitor handles, status and watched paths, and delivery mechanism in the working log and handoff
  notes. On resume, if the status file's heartbeat is fresh, stop the earlier session's monitors (via logged handles or
  the `pid` in the status file) before starting your own, ignore callbacks from earlier runs, and run `check` before the
  first launch. Stop owned monitors when the run ends.

## Decision logging

Record consequential design or implementation decisions in the `plan/terminal-input-and-scroll` working log (`log.md`)
as they happen, tagged `DECISION` with the alternatives considered and why you chose the one you did.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery whenever the requested behavior and repository
constraints still hold.

Never ask the maintainer anything in conversation (`plans/AGENTS.md`, "Unattended means no questions"): no direct
questions, no harness question tools, no optional offers, and no confirmation prompts. Every fork goes one of two ways:
if it stays within agreed scope and specs, decide it, log `DECISION`, and carry on; if work requires a material scope
expansion, weakened guarantee, omitted required behavior, or an unlisted rule change that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push all consistent work and block per
`plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Things the maintainer should know and
possible follow-ups belong in the delivery report, never as questions or blocks.

## Dependencies

None. (`plans/queue/resize-scrollback-surplus.md` also edits `R-1Q9ZE` in `CONTRACT/terminal-core.md`; the two plans do
not conflict, and whichever lands second simply preserves both edits.)

## Done criterion

The goal is achieved when all three draft PRs exist in one linear stack on the step-6 base, each has passed its `opus`
(`high`) review gate and required validation checks, all five finding files are removed from
`efforts/user-experience-tweaks/` and its `INDEX.md`, `review_feedback_queue/recovery-tooltip-shortcut.md` and its
`review_feedback_queue/INDEX.md` line are removed in PR 1, the plan's `TODO.md` entry is removed in PR 3, and the latest
`## Decisions` entry (if any) is satisfied. Running the whole-stack spec-compliance review, running the holistic
user-facing text review, reassessing the effort in the report, and delivering the report are the executor's closing
steps (`plans/.agents/executing.md`, "Executing one plan", step 11); merging is the landing monitor's job.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Paths** (2 shards):
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-gui/src/actions.rs \
    crates/gui/farhelm-gui/src/focus/CONTRACT.md \
    crates/gui/farhelm-gui/src/terminal.rs \
    crates/gui/farhelm-gui/src/terminal/attached.rs \
    crates/gui/farhelm-gui/src/terminal/set.rs \
    crates/gui/farhelm-gui/src/terminal/INTERNALS.md \
    crates/gui/farhelm-gui/src/session_pane.rs \
    crates/gui/farhelm-gui/src/session_pane/CONTRACT.md \
    crates/gui/farhelm-grid-model/src/viewport.rs \
    crates/gui/farhelm-grid-model/src/colors.rs \
    crates/gui/farhelm-grid-model/src/lib.rs \
    CONTRACT/terminal-core.md \
    CONTRACT/terminal-tabs.md \
    CONTRACT/terminal-links.md \
    CONTRACT/attachments.md \
    docs/gpui/parity/terminal.md \
    review_feedback_queue/recovery-tooltip-shortcut.md \
    review_feedback_queue/INDEX.md
  ```
- **Product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part terminal-core`
  - `python3 -B scripts/spec-for --part terminal-tabs`
  - `python3 -B scripts/spec-for --part terminal-links`
  - `python3 -B scripts/spec-for --part session-view`
  - `python3 -B scripts/spec-for --part attachments`
  - `python3 -B scripts/spec-for --part desktop-chrome-and-ui`
  - `python3 -B scripts/spec-for --part keyboard-focus`
  - `python3 -B scripts/spec-for --part sessions-lifecycle`
  - `python3 -B scripts/spec-for --part helm-connection`
  - `python3 -B scripts/spec-for --part sessions-restart`
  - `python3 -B scripts/spec-for --part voice-dictation`

### Must honor

- `R-8SP9C` (`CONTRACT/desktop-chrome-and-ui.md`): Keyboard shortcuts continues to omit terminal copy, paste, select
  all, and paging on both platforms.
- `R-4J7VJ`, `R-M5CSB` (`CONTRACT/desktop-chrome-and-ui.md`), `R-KJ5VF` (`CONTRACT/global.md`), `R-NJES0`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-R6TZG` (`CONTRACT/keyboard-focus.md`): Disabled New terminal
  keeps its accessible name, hover help, unavailable state, and matching sibling-button reasons; the terminal palette
  stays dark in both light and dark desktop appearances.
- `R-R3P45`, `R-834EB`, `R-17VXP` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), `R-RP3S2`
  (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`), `R-Y35VV` (`CONTRACT/keyboard-focus.md`), `R-CAP7W`
  (`CONTRACT/terminal-core.md`), `R-9066H` (`crates/farhelm-terminal-emulator/CONTRACT.md`): Terminal keys live in
  `TERMINAL_KEYS` with no multi-key chord prefix; `ctrl-shift-c` on Linux is owned by the terminal and never leaks to
  the program, keyboard input keeps the legacy xterm encoding, and programs receive the same input as before.
- `R-KB6F9` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-3FK26`, `R-BDRZG`, `R-5QGED`, `R-D132T`, `R-TASG4`
  (`CONTRACT/terminal-links.md`): Every clipboard write uses the counted write; failures stay silent; programs never
  read the clipboard; completed selections still auto-copy and keep the drag-copy notice.
- `R-BTRYC`, `R-Z9B69`, `R-0E2HJ` (`CONTRACT/terminal-links.md`), `R-V6974`
  (`crates/gui/farhelm-grid-model/CONTRACT.md`): Hovered web links keep exact stretch/hidden-text/budget rules;
  unseen-ink detection (`colors::unseen`) stays unchanged.
- `R-J1KKS`, `R-GC548`, `R-8DYB5` (`CONTRACT/terminal-core.md`), `R-5XHEA`
  (`crates/farhelm-terminal-emulator/INTERNALS.md`, not routed): Palette, cursor, and background colors stay unchanged;
  `colors.rs` holds no third copy of the terminal palette (callers pass theme inks in).
- `R-1G35Z`, `R-WQ1JJ`, `R-7BF1B`, `R-DQE5Y`, `R-1Q9ZE`, `R-6F2BJ`, `R-1S5V7`, `R-RVW58`, `R-QT6HH`
  (`CONTRACT/terminal-core.md`), `R-7MX1P`, `R-8P5PE` (`crates/farhelm-supervisor/src/grid/CONTRACT.md`): Text-size
  steps resize open terminals except retained ended full-screen frames (`R-7BF1B`), alternate screens hide primary
  history (`R-DQE5Y`), resizing evicts nothing and resend ordering/chunking stays unchanged, the lost-output notice
  stays reachable, and a stalled viewer keeps its last screen until the user asks.
- `R-PGWZB`, `R-DYVZK`, `R-KAMR0` (`CONTRACT/attachments.md`), `R-FSQB0` (existing show-vs-type conditions), `R-6YTCT`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), `R-D30DP`, `R-MC1DX` (`CONTRACT/voice-dictation.md`): Ordinary
  uploads still count as terminal input for `voice_guard`, keep existing show-vs-type and interruption rules, and
  dictated recordings keep their upload/recovery lifecycle and continue scrolling to the bottom via `send_user`.
- `R-DEXZZ` (`CONTRACT/sessions-lifecycle.md`), `R-08Z5Q` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`),
  `R-M0DN7`, `R-Z6GFB`, `R-91B8Y`, `R-XEDC6` (`CONTRACT/terminal-tabs.md`), `R-S4T8H`, `R-5H8MK`, `R-WHJ9X`, `R-58N4A`,
  `R-48MNQ`, `R-0BN45`, `R-RSRBF`, `R-KXZG3` (`CONTRACT/session-view.md`), `R-8E0C9`, `R-V4P1S`
  (`CONTRACT/keyboard-focus.md`), `R-VW7J4` (`CONTRACT/terminal-links.md`): Single refusal decision (`menu::refused`)
  and `session_list::availability` reasons, silent chord refusal, recovery-card help, enabled tab-open warnings,
  existing `Opening` placeholder tab, dimmed terminal and local wheel scrolling while disconnected (captured at swap so
  disconnected scrolling counts), and unchanged replay/history-floor rules.
- `R-YHMHC`, `R-TK73X`, `R-RS0C3` (`CONTRACT/sessions-restart.md`), `R-J75PP`
  (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`): Restart shows the new run's screen, keeps old
  scrollback above it, leaves shell tabs alone (so this window's Restart lands the main terminal on the live screen
  while shell tabs keep their places), and a refused Restart leaves the viewer attached and its reading place intact.
- `R-KD04V`, `R-TQH4R` (`CONTRACT/helm-connection.md`), `R-PFA82` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): A
  window reset drops remembered reading places (stored under the UI-session owner, not an app-wide global like
  `ShownTerminals`), keeping `R-TQH4R`'s survivor list true.
- `R-WZMRH` (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), `R-HVC9C`, `R-ESYF1`, `R-DVRZ1`, `R-NQFDG`, `R-Z88Y9`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): Terminal remains uncached; every viewport move from a restore
  withdraws the paint record, refreshes the hovered link, and notifies; only listed events cancel a drag; remembered tab
  choice and restoration stay intact.
- `R-688BZ` (`CONTRACT/terminal-core.md`), `R-VVQ91` (`CONTRACT/global.md`), `R-B37QE` (`CONTRACT/session-identity.md`),
  `R-Q6PFX` (`crates/gui/INTERNALS.md`), `R-ZNM9G` (`crates/farhelm-proto/src/grid/CONTRACT.md`), `R-SDPP7`, `R-48XTJ`,
  `R-WT484` (`INTERNALS.md`): Reading places stay bounded in both entry count and per-entry data (fixed-size
  fingerprints, never logged, in memory only), keyed by the full session reference and tab, matching stays GPUI-free in
  `farhelm-grid-model` and omits wide-wrap padding via `selection_text`, no per-harness/per-provider branch outside
  mapped places, and no copyleft code.

### Must change

All edits below are routine feature-level alignments following directly from the settled findings (none touches security
boundaries, cross-cutting principles, or maintainer-confirmed decisions):

1. **`R-C1C20`** (`CONTRACT/terminal-tabs.md`, **PR 1**) — _follows directly from disabled New terminal hover help (also
   settles `review_feedback_queue/recovery-tooltip-shortcut.md`)_:
   - **Current Summary**:
     > `Cmd+T` (macOS) / `Ctrl+Shift+T` (Linux) opens a new shell tab as New terminal does, from anywhere in the main
     > window; New terminal's tooltip names the chord.
   - **Planned new Summary**:
     > `Cmd+T` (macOS) / `Ctrl+Shift+T` (Linux) opens a new shell tab as New terminal does, from anywhere in the main
     > window; New terminal's tooltip names the chord, or says why no tab can be opened while the recovery card
     > (R-S4T8H), a pending request, a question drawn in place or an environment change refuses one.
   - **Current Detail**:
     > It works with the terminal focused too. While the recovery card applies, New terminal's tooltip says why no tab
     > can be opened instead of naming the chord (R-S4T8H).
   - **Planned new Detail**:
     > It works with the terminal focused too. New terminal's tooltip gives the reason instead of naming the chord while
     > the recovery card applies (R-S4T8H), and while a request on the session, a lifecycle question drawn in place or a
     > change to its environment refuses a new tab (R-DEXZZ). A question hanging from the session's row or header also
     > refuses one, but a press elsewhere closes it, and the tooltip doesn't change.
   - Append PR 1's disabled-help tests to `enforced_by`.

2. **`R-FSQB0`** (`CONTRACT/attachments.md`, **PR 1**) — _follows directly from ordinary uploads leaving viewport and
   selection alone (existing 2026-12-24 / 2026-12-26 show-vs-type decisions stay untouched)_:
   - **Current Summary** (second sentence):
     > When it finishes, the path goes at the current cursor position or becomes a chip on the receiving draft, even if
     > set aside during recall or while the chat isn't shown.
   - **Planned new Summary**: Keep the existing summary and insert immediately after that second sentence:
     > Typing an ordinary upload's path into a terminal neither scrolls a view the user has scrolled back nor clears a
     > selection or ends a drag.
   - **Detail**: Unchanged. Append PR 1's new attachment tests to `enforced_by`.

3. **New rule `R-COPY`** (`CONTRACT/terminal-links.md`, under "Selection and the clipboard" beside `R-TASG4`, **PR 1**;
   mint ID via `python3 -B scripts/spec-for new-id`) — _documents the terminal copy chord across macOS and Linux_:
   - **Current text**: No current rule.
   - **Planned Title**: `The terminal copy key`
   - **Planned new Summary**:
     > In a focused terminal, `Cmd+C` (macOS) or `Ctrl+Shift+C` (Linux) copies the local selection again. With nothing
     > selected it leaves the clipboard alone. The key never reaches the program.
   - **Detail**: Keep concise (mention that `R-8SP9C` keeps terminal copy out of Keyboard shortcuts) and list PR 1's
     action and key-owner tests in `enforced_by`.

4. **Manifest routing pin** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`, **PR 1**):
   - Add the minted `R-COPY` ID to `implements_rules`, since `actions.rs` binds the chord.

5. **New rule `R-NEW`** (`CONTRACT/terminal-core.md`, under "What a terminal keeps" after `R-1Q9ZE`, **PR 3**; mint ID
   via `python3 -B scripts/spec-for new-id`) — _replaces the draft's removed `R-RSRBF` edit in the right part_:
   - **Current text**: No current rule.
   - **Planned Title**: `A scrolled-back terminal keeps its place`
   - **Planned new Summary**:
     > A terminal scrolled back into its history keeps its reading place across resizes, text size steps, history sent
     > again, reconnects, and a switch to another session and back. If history sent again no longer has that text, a
     > terminal attached again opens at about the same depth in what is left, and one that stayed attached shows the
     > live screen. A terminal following live output stays at the bottom. After this window's Restart the main terminal
     > starts at the live screen; shell tabs keep their places (R-RS0C3). After a window reset every terminal starts
     > there (R-TQH4R).
   - **Planned new Detail**:
     > The place is matched by its content and position in retained history rather than wrapped row numbers, because a
     > rewrap changes row numbers and output that arrived while away shifts the bottom. Output that displaces the text
     > while the terminal stays attached leaves the view at the oldest retained line. Scrolling, typing, or anything
     > else that moves or returns the view to the bottom cancels a restore still waiting for history. A selection is not
     > kept across resizes or history resets. While a running program shows its full-screen display there is no place to
     > keep (R-DQE5Y). Places are held in memory for the current UI session for a bounded number of terminals, so in a
     > long UI session a saved place can be dropped, storing only bounded per-entry matching data and never logged
     > (R-688BZ, R-PFA82, R-KD04V). A Restart this window did not start may keep the place, and shell tabs are untouched
     > by Restart (R-RS0C3).
   - **`enforced_by`**: PR 3's grid-model and GUI tests (resize, text size, history resend, multi-chunk resend,
     single-batch reset/history/restore, `CSI 3 J` / unmatched live-frame drop with non-empty history, evicted-text
     reattach fallback, cancelled restore, reconnect, session switch, early departure, cut-off replay, Restart and
     refused Restart, window reset, and long-line memory bound).

6. **`R-X2Z4P`** (`CONTRACT/terminal-core.md`, **PR 3**) — _aligns recovered-terminal landing with `R-NEW`_:
   - **Current Summary**:
     > The recovery phase shows in the terminal with a way to retry at once during scheduled waits (shown unavailable
     > while an attempt is under way). A recovered terminal reattaches like any attach, landing where the session is
     > now.
   - **Planned new Summary**:
     > The recovery phase shows in the terminal with a way to retry at once during scheduled waits (shown unavailable
     > while an attempt is under way). A recovered terminal reattaches like any attach, landing where the session is now
     > or, if it was scrolled back, at the reading place R-NEW keeps.
   - **Detail**: Keep the existing detail (`"A recovered terminal does not scroll its history past again."` and the
     `Reconnect now` sentence) and append PR 3's reconnect test to `enforced_by`.

7. **`R-7V1TS`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, **PR 3**) — _records that a history reset still
   abandons a pending file hover check even when the reading place stays_:
   - **Current Summary**:
     > A file hover is the link under the pointer: the same link on a redraw keeps its host check, a changed link is a
     > new hover and checks again, and leaving abandons the check; a joined path the host can't find or read gives way
     > to the row's own path (R-1TGWM).
   - **Planned new Summary**:
     > A file hover is the link under the pointer: the same link on a redraw keeps its host check, a changed link is a
     > new hover and checks again, and leaving, or a history reset, abandons the check; a joined path the host can't
     > find or read gives way to the row's own path (R-1TGWM).
   - **Detail**: After `Leaving drops the check, and dropping its future abandons the request on the helm.`, add
     `So does a history reset, even if the same link is found again.` Cite
     `test:files/tests.rs::a_pending_history_check_is_not_used_after_a_same_number_same_text_reset` in `enforced_by`.

8. **Manifest routing pin** (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`, **PR 3**):
   - Add the minted `R-NEW` ID to `implements_rules` (beside `R-1G35Z` and `R-WQ1JJ`, since `session_pane` drives
     `leave_session`, Restart handling, and UI-session lifecycle for reading places).

### Concern checklist

- **Root `INTERNALS.md` concern triggers**:
  - `R-3BX7G` (helm–supervisor wire): No — GUI-only changes; no helm or supervisor wire messages change.
  - `R-6D400` (terminal and agent host wire): No — no terminal-host or agent-host wire frames, client tags, or snapshots
    change.
  - `R-RDJKN` (release site and web): No — no remote fetch, website, or feedback endpoint changes.
  - `R-ZM4W8` (persisted state): No — remembered reading places live in memory for the current UI session only (dropped
    on window reset, unlike `ShownTerminals`), with no schema, preference, or file-format changes.
  - `R-QMPWJ` (running sessions): No — older running sessions and terminal hosts replay the exact same grid frames.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`)**:
  1. Older/newer component wire or persisted compatibility: No — wire messages, protocol version, and persisted state
     are unchanged.
  2. Surviving restart or running session after update: No — nothing persisted changes; running sessions continue
     replaying unchanged.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: Yes (checked; no material change) — opened
     `CONTRACT/terminal-core.md`, `CONTRACT/terminal-links.md`, `CONTRACT/attachments.md`, `CONTRACT/terminal-tabs.md`,
     `CONTRACT/session-view.md`, and `crates/farhelm-terminal-emulator/CONTRACT.md` (`R-9066H`). On Linux,
     `Ctrl+Shift+C` is now owned by the terminal (previously `grid_input.rs` already encoded it to no bytes, so programs
     receive the same nothing); ordinary file uploads still type the exact same path at the cursor; selection/link
     contrast and reading-place preservation are purely viewer-side.
  5. Outbound connection, credential flow, trust decision, or destructive action: No.
  6. Per-harness or per-provider branch outside mapped places (`R-48XTJ`): No.
- **Short UI operations** (`.agents/spec-compliance-review.md`, "Short UI operations"): Complies — no new async UI
  operation or dialog is introduced; `Ctrl+Shift+C` is a synchronous local clipboard write, ordinary file uploads are
  already explicitly non-blocking under `R-FSQB0`, and New terminal's existing refusal and `Opening` placeholder tab
  (`R-DEXZZ`, `R-Z6GFB`, `R-8E0C9`) stay unchanged (PR 1 only adds explanatory disabled hover text).

### Execution-time spec review

Run the whole-stack spec-compliance review once at delivery per `plans/.agents/executing.md`, "Executing one plan", step
11, and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under
`### Must change` that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.

## Decisions

### 2026-12-29: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-29 (claim 2ac309).
>
> ### When two Restarts time out, which reading position should win?
>
> Switching sessions used to lose your place in terminal history. The drafts restore it on return, with one exception
> for Restart. The plan asks Farhelm to show the new run at the live screen after Restart from this window, and keep
> your place in scrollback if the host refuses before you return. Restart carries the old scrollback into the new run.
> Restoring it by mistake can hide that the run changed. Shell tabs keep their own positions either way.
>
> Suppose the host is slow to answer Restart. You switch away and back while the old run is still there, scroll up, then
> try Restart again. The helm stops waiting for each reply before it arrives. One refusal arrives in Notifications. It
> identifies the session and action, but neither attempt has an identifier in that notice. A newer refusal can also
> replace the earlier one before the window sees it. The draft checks for successful Restarts in the session list too,
> but sometimes it still cannot tell whether the latest request failed or can still replace the run.
>
> **May the main terminal show live output once on the next reattach when the window cannot rule out a replacement?** I
> recommend yes. That keeps the new run visible at the cost of sometimes losing your reading position after a refused
> retry. You can still scroll back manually through retained history. A refusal the window can attribute before reattach
> still preserves your place. This requires an explicit exception to the plan's refusal guarantee. In the new
> reading-place rule (R-SA04J), keep “After this window's Restart the main terminal starts at the live screen and shell
> tabs keep their places (R-RS0C3).” and add “Keep the main terminal's place on a known refusal before reattach. If the
> window cannot tell whether the run changed, show the live screen once on reattach.”
>
> Treating the refusal as final would instead restore the old position. If Restart succeeded, you might miss the new run
> until you scroll down to the bottom.
>
> To avoid either tradeoff, extend the plan so the helm and window can identify individual outcomes and which run a
> terminal belongs to. That preserves both guarantees but needs changes to the messages exchanged between components,
> beyond the approved GUI work.

The maintainer's answer:

Answered by the landing monitor on the maintainer's behalf, under the standing delegation for blocked plans. The product
council decided it. All three members agreed and were confident:
`product-council/decisions/2026-12-29-reading-place-after-restart.md` (#7334).

**Decision: neither option in the question. The terminal says which run of the agent it shows, and the window compares
that with the run you were reading.**

- Same run as when the place was saved: open at that place. This covers a refused Restart, however many you tried and
  whenever the refusal arrives.
- A new run: open the agent's terminal at the bottom. This covers a slow Restart that happens after you have come back
  and scrolled up again, and a Restart started from another window or by an agent.
- The saved place or the terminal doesn't name a run (an older host): open at the bottom, as today. Add no fallback for
  this case.
- Shell tabs keep their places. Restart doesn't touch them.

**How.** The supervisor already keeps the number of the agent's run with each agent terminal, for as long as the
terminal lives. Send it as an optional field in the first message of an attachment (`GridOutput::Hello`), leave it out
for shell tabs, and save it with the reading place. Then remove what the draft added to work out whether a Restart
happened: the record of sent Restarts, the counting of unanswered ones, the matching of late notices and successes, and
their tests. If something there turns out to serve another purpose, keep only that part. If the supervisor can't give
the number for a terminal that was already running before an update, treat it as an older host.

**No protocol version of its own.** The field is optional and a missing one is harmless, which is what the rule for
optional fields asks for (R-GHG95). Main's version 129 hasn't been released, so if this lands before it ships, every
released host will send the number.

**What this changes in the plan.** It goes past the window now, into the message format, the supervisor and what relays
the message. It replaces the plan's "Session Restart from this window" step, the matching must-honor text and its
Restart tests.

- In the new reading-place rule, replace the planned sentence about this window's Restart with: "A place in the agent's
  terminal is kept only while the terminal shows the same run of the agent. With a new run, or when the host doesn't say
  which run it is, a terminal attached again starts at the live screen. Shell tabs keep their places (R-RS0C3)."
- In that rule's detail, drop the sentence saying that a Restart this window did not start may keep the place.
- Add the new field to the contracts of the modules that own the message and send it, with whatever manifest entries
  that needs. These are routine edits that follow from this decision. Adjust the wording where the code calls for it, as
  long as the behavior above stays.
- Test the same run, a new run, a missing number on either side, a slow Restart after returning, a Restart from
  elsewhere, and shell tabs. Test on the supervisor's side that the number is sent and that a Restart changes it.

Review all of it again as usual, including the whole-stack specification review before delivery.

**Tradeoff.** The work reaches further than planned for a rare case. In return the right place is found every time the
run is known, and the part that reviews kept finding faults in goes away. What remains is that a host with an older
Farhelm that doesn't name the run forgets your place in the agent's terminal when you switch sessions or reconnect,
until it is updated. No output is lost, and that is no worse than today.

In the report, under "things you should know" or "open questions and possible follow-ups", describe the original block
and this choice, say that the outcome was confident, and link the decision, so the maintainer can revisit it.

### 2026-12-29: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-29 (claim 8da82e).
>
> ### When resizing moves the line you were reading onto the live screen, when should Farhelm start following output?
>
> Scroll up one line in a busy terminal. The last line of history is a prompt, and the screen shows several identical
> prompts. Make the window one row taller. Your prompt now fits on the live screen. The program prints one more prompt,
> pushing yours back into history. When the next message arrives, should the view move with it or stay on your prompt?
>
> The draft keeps your place if your prompt is in history when the host sends history again. If it has moved onto the
> live screen, the draft tries to follow new output. But the host sends long histories in pieces. The window can receive
> exactly the same messages whether that last prompt was already in the history being sent or arrived just afterwards.
> The run number approved for Restart cannot help because the run is the same.
>
> The draft can jump to another copy of a prompt after a quick shrink and grow, or forget a wrapped line when the rest
> of it arrives late. Keeping the screen match provisional instead can pull someone back into history after they see
> live output. No text is lost. You can scroll to the passage or back to the bottom.
>
> **May the supervisor tell the window where the history being sent ends?** I recommend yes. Include the end it already
> knows when it starts sending history again. Keep your place if the passage was in that history. Follow new output if
> the passage had moved onto the screen. With an older host that omits the end, prefer the saved passage if it arrives
> later, even if that moves the view back into history. This extends the approved message change beyond Restart.
>
> The reading-place rule says “A terminal following live output stays at the bottom” (R-SA04J). I propose adding “If the
> passage returned to history before the host started resending it, keep your place. If it was on the live screen at
> that moment, follow new output even if it later scrolls back into history. If the host does not say where the resent
> history ends, a later matching passage can still restore the old place.”
>
> The narrower option is to leave the messages alone and allow that later match on all hosts. That saves a change to the
> supervisor but can hide new output until you scroll to the bottom.

The maintainer's answer:

The landing monitor is answering on the maintainer's behalf under the blocked-plan delegation. Yes, extend the messages
beyond Restart. The
[council decision](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-29-terminal-reading-place-after-resize.md)
was tentative.

If you make the window taller while reading a build error, keep the same line at the top and your position within it as
long as it was still in history when the supervisor started resending history after the resize settled. If it was back
on the live screen then, follow output even if that line immediately scrolls off again. Apply this across session
switches and ordinary reconnects too. If the line aged out, show the oldest line left. An offset within a partly trimmed
first line can be approximate.

Update the reading-place rule and affected contracts accordingly. On attach and reset, allow optional fields identifying
the history generation, how many whole logical lines have been dropped and where the resent history ends. Track the line
by number before wrapping. Matching text can jump to another identical prompt. Follow live output on a clear, supervisor
restart or reconstruction, or when an older host omits this information. Keep the checkpoint format unchanged. Use the
repository's patch procedure for any vendored changes.

All three members chose line numbers. One remained unsure about losing the place on recovery, which can look like a
brief disconnect. Saving it permanently would add a compatibility obligation. One would try the same position after a
clear in case the program reprints everything. We don't know how often that would help, and it can show unrelated
output. Include the original block, tentative choice, tradeoff, uncertainty and record link as an FYI or possible
follow-up in the report.
