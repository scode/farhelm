# Improve terminal path linking, light-background cursor, reconnect/tab feedback, and file/tunnel errors

**Estimated executor effort:** Large — four linear draft PRs resolving thirteen verified UX findings across
`farhelm-grid-model`, `farhelm-gui`, `farhelm-supervisor`, and `farhelm-helm`, with unit, GUI, and supervisor tests plus
routine spec, manifest, and history updates.

## Goal

Fix thirteen verified user-experience issues in terminal path linking, terminal chrome, session/tab feedback, and
file/tunnel error reporting as a linear stack of four reviewable draft PRs on top of `main@origin`:

1. **Bracketed and parenthesized file paths (`bracketed-file-paths-never-link`)**: Keep a balanced `(...)` or `[...]`
   pair (with any brackets nested in it) inside a recognized printed file path only when path text touches it directly
   on both sides — a name character or `/` directly before its opening bracket, and a name character, `/`, or `.` plus
   an extension directly after its closing bracket — and its contents would not themselves be recognized as a path (such
   as `app/users/[id]/page.tsx`, `app/(auth)/login/page.tsx`, `app/[[...slug]]/page.tsx`, and `report(1).pdf`). Every
   other bracket still delimits as today, so prose, Markdown, call, and diagnostic forms like `(see src/main.rs)`,
   `(src/main.rs)`, `[src/main.rs]`, `[name](src/main.rs)`, `Read(src/main.rs)`, `Update(src/main.rs)`,
   `open(src/main.rs).read()`, `src/app.ts(12,5): error`, and `[INFO]/var/log/app.log` keep offering their paths
   cleanly.
2. **Paths touching table borders or `=` flags (`path-touching-text-never-links`)**: End printed file path tokens at
   Unicode Box Drawing and Block Elements (`U+2500`–`U+259F`, matching `R-D3RVW` for printed URLs) and recognize paths
   immediately after `=` when the prefix before `=` has no `/` and the suffix starts with `/`, `~/`, `./`, or `../`
   (such as `--output=/srv/out/report.csv`, `FILE=~/notes.md`, or `--out=./dist/app.js`), re-applying the scheme and
   `//` refusal checks to the suffix after `=` (so `--registry=//host/pkg` and `SRC=//cdn.test/a.js` offer nothing) and
   without breaking filenames that legitimately contain `=` (such as `dir/a=b.txt`) or the cut-path divider check
   (`starts_with_divider`). Do **not** add speculative second host `stat` lookups for diff `a/`/`b/` prefixes.
3. **File paths with line ranges and `#L` suffixes (`path-with-line-range-never-links`)**: Strip diagnostic line ranges
   (`:12-58`, `:12:4-20`, `:12:4-15:8`) and `#L` line/range anchors (`#L12`, `#L12-L20`, `#L12-20`) from printed paths
   before scheme rejection and extension/path validation so `src/session.rs:12-58`, bare `session.rs:12-58`, and
   `src/main.rs#L12-L20` resolve to their file paths, while `cut_path_link` rejects any head row ending in a stripped
   location suffix (`R-1TGWM`).
4. **Visible terminal cursor on light backgrounds (`cursor-invisible-on-light-background`)**: Reuse
   `farhelm_grid_model::colors::contrasting_ink` and `TerminalElement`'s cell-background lookup helper (both added by
   `terminal-input-and-scroll.md` PR 2) in `TerminalElement`'s `paint_cursor` and `paint_cursor_glyph` to pick between
   `(TERMINAL.cursor, TERMINAL.cursor_accent)` against the covered cell's resolved background (staying strictly on the
   theme's cursor colors per `R-GC548`, never adopting a program's OSC 12 cursor color). Dark-background cells keep
   their exact current appearance (`TERMINAL.cursor` fill/bar/underline/outline and `TERMINAL.cursor_accent` block
   glyph); light-background cells switch to `TERMINAL.cursor_accent` for the cursor and `TERMINAL.cursor` for the block
   glyph. (Hovered-link underline contrast is already covered by `terminal-input-and-scroll.md` PR 2 and is not
   duplicated here.)
5. **Disable text-size buttons at range limits (`text-size-buttons-hide-limit`)**: Disable the `−` (**Smaller**) button
   at the lower bound of `TERMINAL_TEXT_SIZE_RANGE` (`9`) with tooltip `"Smallest text size"` and matching unavailable
   accessible name, and disable the `+` (**Larger**) button at the upper bound (`28`) with tooltip `"Largest text size"`
   and matching unavailable accessible name, preserving `.keeps_focus_on_press()` from `shared-control-feedback.md`.
6. **Plain-language signal exit lines and stop-cause consistency (`signal-exit-line-unexplained`)**: Share one pure
   POSIX-portable signal-description helper (covering common signals whose numbers are identical across Linux and macOS,
   keeping the signal number and hinting on signal 9 that the machine may have run out of memory, while leaving unknown
   or OS-divergent signal numbers numeric) between `terminal/attached.rs` and `direct_agent/transcript.rs`. On the main
   agent terminal's exit line (`attached.rs`), read the session row's stop annotation matching
   `row.info.annotation.as_deref()` against `farhelm_proto::STOP_ANNOTATION`,
   `farhelm_proto::STOP_BEFORE_START_ANNOTATION`, and `farhelm_proto::LEGACY_STOP_BEFORE_START_ANNOTATION` (the same
   three `EndedGlyph::of` recognizes after `supervisor-session-and-checkout-copy.md` lands, `R-ZKTPS`): when present,
   join a known exit code (`"Process exited with status {code} — stopped by user"` for `STOP_ANNOTATION`, or
   `"Process exited with status {code} — stopped before it finished starting"` for both `STOP_BEFORE_START_ANNOTATION`
   and `LEGACY_STOP_BEFORE_START_ANNOTATION`, preserving `R-RSKP3`) and replace a bare signal (`"Stopped by user"` or
   `"Stopped before it finished starting"`). Do not rewrite historical `Item::Exited` rows in
   `direct_agent/transcript.rs` from the session row's annotation (avoiding row-cache invalidation coupling under
   `R-9AFFA`); format `Item::Exited { code: None, signal: Some(signal) }` with the shared portable-signal helper
   instead.
7. **Visible progress after pressing manual Reconnect (`reconnect-press-shows-no-progress`)**: In `AttachedTerminal`
   only (`DirectAgentView::activity_state` already shows `"Connecting…"` in the prompt area during a manual reconnect),
   derive a neutral `"Reconnecting…"` status band directly from existing fields
   (`!self.retired && self.fault.is_none() && self.recovery.is_none() && self.committed.is_some() && !self.live && matches!(self.stream, StreamState::Attaching | StreamState::Attached(_))`)
   — adding no tracked `manual_reconnect` boolean — so pressing **Reconnect** on the red status band over a kept screen
   shows a calm `"Reconnecting…"` `Banner::neutral()` (with its own selector distinct from `STATUS_BANNER_ID`,
   `Role::Status`, an accessible name per `R-R6TZG`, no **Reconnect** button, and no automatic-retry reconnect card per
   `R-QT6HH`, `R-13JEK`, and `R-48MNQ`) until replay goes live, stops again, or automatic recovery takes over (when no
   screen has been shown yet, the existing connecting placeholder shows instead).
8. **Dismissible tab-close error and waiting lines (`failed-tab-close-names-internal-id`, narrowed scope)**: The
   internal-ID wording part is already fixed on `main`. Fix the remaining narrowed finding: reuse (and widen by `OpKey`
   and post-dismiss hook if needed) the shared dismissible outcome-line helper in `session_list/outcome.rs` (added by
   `session-errors-and-retry.md` PR 1) from `TerminalSet::refusals`, giving every tab-close refusal or reply-bound
   waiting line a compact, keyboard-reachable **Dismiss** button (`IconButton` with `Icon::Close`) guarded by
   `ActionFrame::shown_before_press(cx)` (`R-G9KB0`), rendered-content comparison excluding `ReplyBound::seen`,
   double-click swallowing across whatever moves into its place (another line, the terminal, a chat, or the recovery
   card under `R-6V6DF`), and focus-home behavior (`R-S0XCJ`). Omit the **Dismiss** button while `TerminalSet` is inert
   under the unreachable-host card (`R-WHJ9X`). Dismissing forgets `OpKey::tab(&key, &tab_id)` and drops any matching
   pending `refused_closes` notice so an already-dismissed refusal does not later emit a redundant window notice.
9. **Plain, actionable New terminal failures (`failed-new-terminal-message-unclear`)**: Drop raw session and tab IDs,
   socket paths, `"terminal host"` jargon (`R-6GBV1`), and repeated `"could not open a terminal tab for session <id>: "`
   / `"Farhelm couldn't open a terminal tab for session <id>."` preambles from `open_tab`
   (`crates/farhelm-supervisor/src/service/core.rs`) and both `unwind_unstarted_tab` and `discard_failed_host_tab`
   (`crates/farhelm-supervisor/src/service/core/host_tabs.rs`), translating shared typed errors (`SpawnError`,
   `AdoptError`, `HostTerminal::probe`, `HostsDirError`) in `host_tabs.rs` without altering their shared display texts,
   and logging session/tab IDs, socket paths, and full error chains via `tracing::warn!` on every failure branch
   (`R-YNDD0`, `R-X0VQ2`, `R-RJVZX`). For an unreadable terminal, share one helper with `host_attach_refusal`
   (`crates/farhelm-supervisor/src/service/handlers.rs`) using program-neutral wording (`R-6PA0Z`) so unsafe folders
   show their repair text, `LaunchRecovery::FolderUnreadable` explains that Farhelm is still checking which terminal
   belongs to the session, `may_pass()` says `"Try again shortly."`, `is_from_newer_version()` says
   `"Update Farhelm on this host."`, and lasting unreadable states never advise Restart (`R-NNGTQ`) and offer Delete
   only when the terminal is identified or adopted. Still name unconfirmed leftovers (the new terminal, its processes,
   or both) in plain words (`R-QM9QE`).
10. **Chat-accurate interrupted attachment wording (`failed-attachment-talks-of-paths`, narrowed scope)**:
    `failure_line` already uses `", and nothing was added to the draft"` for `StreamKind::DirectAgent` on `main`. Fix
    the remaining unfixed half: record `kind: StreamKind` on `Interrupted` in `Attachments::hand_over`
    (`crates/gui/farhelm-gui/src/terminal/attachments.rs`) and branch `interrupted_line` on `kind` so an interrupted
    sent upload from a direct-agent chat says
    `" was interrupted — couldn't confirm whether it uploaded, and nothing was added to the draft"` instead of
    `", and no path was inserted"`.
11. **Name the file on copy-contents failures (`download-failure-names-no-file`)**: Show the `File: <name>` second line
    on the terminal and chat file status line for failed contents copies (`Notice::CopyInterrupted`), reusing
    `Status::words()`'s two-line layout in `crates/gui/farhelm-gui/src/terminal/files/download.rs` (including when a
    replaced copy failure returns after a download failure leaves).
12. **Identify this computer on local download save failures (`local-save-error-omits-computer`)**: Wrap local
    filesystem errors in `NativeSave::create`, `NativeSave::write_chunk`, and `NativeSave::publish`
    (`crates/farhelm-helm/src/downloads.rs`) so failures saving to Downloads clearly name Downloads **on this computer**
    in plain language (full disk via `ErrorKind::StorageFull`, permission denied via `ErrorKind::PermissionDenied` with
    a macOS **System Settings → Privacy & Security → Files and Folders** hint under `#[cfg(target_os = "macos")]`, or a
    generic local-Downloads prefix without leaking hidden `.farhelm-download-*` staging paths from `tempdir_in`), while
    preserving quarantine-mark, companion-check, and verify/removal failure wording intact even when cleanup of a
    reserved or staged file also fails (`R-4NRBB`, tracked via a local `Cell<bool>` in `publish` rather than relying
    only on a wrapped error type that `StagedStream` rebuilds on double failure), preserving folded
    `"; could not remove …"` cleanup notes on every `ErrorKind`, and leaving remote transfer errors and
    `"the app is quitting"` refusals untouched.
13. **Name the port and host on failed tunnel opens, without "helm" jargon (`failed-tunnel-open-names-no-link`)**: Pass
    the tunneled loopback `port: u16` (extracted via `tunnel_port(&url)` in `send_open`) through `start` to `settled` in
    `crates/gui/farhelm-gui/src/terminal/tunnels.rs` (no URL sanitizer needed since a `u16` cannot carry credentials or
    queries), store `Failure::Open { port: u16, reason: HostText }`, and return `HostSentence` lines from
    `Tunnels::notice` (`R-N9C6S`) rendering `"Couldn't open port {port} on {host}: {reason}"` (or
    `"Couldn't open port {port}: {reason}"` when no host name is known) with `host` and `reason` as separate isolated
    `.host(...)` segments. Replace `"the helm is shutting down"` with `"Farhelm is shutting down"` in
    `crates/farhelm-helm/src/tunnels.rs` (`open_from`), leaving existing `"not connected to the helm"` close failures in
    `terminal/tunnels.rs` consistent with the rest of the app.

### Acceptance criteria

1. **PR 1 (`plan/terminal-links-and-chrome-polish/01-terminal-file-path-linking`)**:
   - In `crates/gui/farhelm-grid-model/src/paths.rs`:
     - Extract one small `is_box_or_block(ch: char) -> bool` predicate for `\u{2500}..=\u{259f}` reused by
       `is_rule_glyph`, `ends_chunk`, and `text_links_in_excerpt` (matching `R-D3RVW` for printed URLs). Keep
       `starts_with_divider` in `cut_path_link` inspecting raw `rest` unchanged (add a regression test).
     - Update `path_tokens` so a balanced `(...)` or `[...]` pair (with any brackets nested in it) stays inside a path
       token **only** when path text touches it directly on both sides — a name character or `/` directly before its
       opening bracket, and a name character, `/`, or `.` plus an extension directly after its closing bracket — **and**
       its contents would not themselves be recognized as a path. Every other bracket still delimits as today, including
       quotes (`"`, `'`, `` ` ``, `<`, `>`), braces (`{`, `}`), unbalanced/outer brackets, and Markdown's `](`. Preserve
       the whole-chunk scheme refusal so `javascript:alert(document.domain)` still offers nothing (`R-2F1VQ`).
     - In `text_links_in_excerpt`, at a cut end (`cut.is_some()`), parentheses and square brackets (`(`, `)`, `[`, `]`)
       do **not** settle where a path ends; only `ends_chunk` and the other delimiters (`"`, `'`, `` ` ``, `<`, `>`,
       `{`, `}`) do (`R-NGDBY`).
     - In `cut_path_link`, measure the tail's first token with the same bracket rule, judged on the joined line, so a
       bracket pair inside or at the start of the tail counts toward `tail_columns` (`R-1ZDXK`).
     - In `path_tokens`, when a token contains `=` whose prefix before the first `=` contains no `/` and whose suffix
       after `=` starts with `/`, `~/`, `./`, or `../`, advance the token start past `=` and apply the `scheme_bearing`
       (scheme, `://`, and leading `//`) refusal checks to the token **after** advancing past `=`, so
       `--output=/srv/out/report.csv`, `FILE=~/notes.md`, `--out=./dist/app.js`, and `CFG=../a.toml` link to their
       paths, `--registry=//host/pkg` and `SRC=//cdn.test/a.js` offer nothing (`R-57YR9`, `R-2F1VQ`), and filenames
       containing `=` such as `dir/a=b.txt`, `a=b.txt`, or `FILE=src/main.rs` stay intact.
     - Extend `LOCATION` (used by `without_location` / `without_suffix`) to strip line ranges (`:12-58`, `:12:4-20`,
       `:12:4-15:8`) and `#L` anchors/ranges (`#L12`, `#L12-L20`, `#L12-20`) in addition to `:line` and `:line:col`, so
       `src/session.rs:12-58`, bare `session.rs:12-58`, `src/main.rs#L12`, and `src/main.rs#L12-L20` resolve to their
       file paths without failing the `SCHEME` check. Keep `cut_path_link` rejecting a head row that ends in a stripped
       location suffix (`R-1TGWM`).
   - Update and add unit tests in `crates/gui/farhelm-grid-model/tests/paths.rs` covering:
     - Positive bracketed/parenthesized paths: `app/users/[id]/page.tsx`, `app/(auth)/login/page.tsx`,
       `app/[[...slug]]/page.tsx`, `report(1).pdf`, `Update(app/[id]/page.tsx)` -> `app/[id]/page.tsx`.
     - Delimited non-internal brackets that must keep linking their inner/adjacent paths: `(see src/main.rs)`,
       `(src/main.rs)`, `[src/main.rs]`, `[name](src/main.rs)`, `Read(src/main.rs)`, `Read(src/main.rs:12)`,
       `Update(src/main.rs)`, `open(src/main.rs).read()` -> `src/main.rs`, `src/app.ts(12,5): error` -> `src/app.ts`,
       `[INFO]/var/log/app.log` -> `/var/log/app.log`, and `javascript:alert(document.domain)` -> nothing.
     - Cut excerpt safety (`text_links_in_excerpt`): `src/report.rs(1).txt` cut after `(` and after `(1)` offers
       nothing, plus box-drawing boundaries.
     - Cut-path width and dividers (`cut_path_link`): bracketed path cut before `[` and cut inside the preceding name
       (`src/components/us` + `ers/[id]/page.tsx`), box-drawing/ASCII dividers still blocking joins, and stripped range
       / `#L` location suffixes blocking joins.
     - Update the two existing divider tests that box-drawing separators change: in
       `the_divider_rule_needs_three_rule_glyphs_at_the_tails_start`, move `──` from the joined tails to the refused
       ones; in `a_divider_line_below_a_path_is_never_its_continuation`, build the "letters first" premise from `ab`
       plus 78 `-` instead of 78 `─`; update both docstrings to match.
     - Table borders and `=` prefixes: tight box-drawing table cells (`│src/main.rs│`), `--output=/srv/out/report.csv`,
       `FILE=~/notes.md`, `dir/a=b.txt`, `FILE=src/main.rs` staying one token (not stripping `FILE=`), and
       protocol-relative refusals `--registry=//host/pkg` and `SRC=//cdn.test/a.js` offering nothing.
     - Line ranges and `#L` anchors: `src/session.rs:12-58`, `session.rs:12-58`, `src/main.rs#L12`,
       `src/main.rs#L12-L20`.
   - Apply PR 1's spec updates in `## Spec compliance`, `### Must change`:
     - Update `R-E1B0S` in `crates/gui/farhelm-grid-model/CONTRACT.md` (summary, detail, `enforced_by`).
     - Update `R-1ZDXK` in `crates/gui/farhelm-grid-model/INTERNALS.md` (detail, as listed).
     - Update `R-N67K8` and `R-1TGWM` in `CONTRACT/file-links.md` (summary/detail as listed, `enforced_by`).
   - Delete `efforts/user-experience-tweaks/bracketed-file-paths-never-link.md`,
     `efforts/user-experience-tweaks/path-touching-text-never-links.md`, and
     `efforts/user-experience-tweaks/path-with-line-range-never-links.md`, remove their bullets from
     `efforts/user-experience-tweaks/INDEX.md` (decrementing **Terminal and shell tabs** by 3), and add a changelog
     fragment under `releasing/changelog.d/`.

2. **PR 2 (`plan/terminal-links-and-chrome-polish/02-cursor-contrast-and-text-size-limits`)**:
   - In `crates/gui/farhelm-gui/src/terminal.rs`:
     - Reuse the private cell-background lookup helper added on `TerminalElement` by `terminal-input-and-scroll.md` PR 2
       for the cursor's single cell `(row, cursor.x)` instead of writing a second `PaintRun` scan.
     - Use `farhelm_grid_model::colors::contrasting_ink(cell_bg, light, dark)` (introduced by
       `terminal-input-and-scroll.md` PR 2) with the theme's own pair `(TERMINAL.cursor, TERMINAL.cursor_accent)` to
       pick the cursor color for every shape and state (unfocused outline, focused block, bar, and underline), and use
       the other color of that pair for `paint_cursor_glyph` (the glyph and block-drawing rects under a focused block
       cursor). Keep `R-GC548` intact: never adopt a program-supplied OSC 12 cursor color, and leave dark-background
       terminals visually identical to before.
     - Add tests in `crates/gui/farhelm-gui/src/terminal/tests.rs` verifying dark-background cells still paint
       `TERMINAL.cursor` (with `TERMINAL.cursor_accent` block glyph), while light-background cells (both explicit light
       cell background and light OSC 11 default background) paint `TERMINAL.cursor_accent` for bar, underline, unfocused
       outline, and focused block cursors (with `TERMINAL.cursor` for the block glyph).
   - In `crates/gui/farhelm-gui/src/terminal/text_size.rs`:
     - Compute `at_min = points <= *TERMINAL_TEXT_SIZE_RANGE.start() as u8` and
       `at_max = points >= *TERMINAL_TEXT_SIZE_RANGE.end() as u8`.
     - When `at_min`, disable `SMALLER_ID` (`.disabled(true)`), set its hover help to `"Smallest text size"` (below),
       and set its accessible name via `unavailable_name("Smaller terminal text", "Smallest text size")`.
     - When `at_max`, disable `LARGER_ID` (`.disabled(true)`), set its hover help to `"Largest text size"` (below), and
       set its accessible name via `unavailable_name("Larger terminal text", "Largest text size")`.
     - Keep `.keeps_focus_on_press()` from `shared-control-feedback.md` and keep `step`'s clamp unchanged so keyboard
       shortcuts past either end still do nothing.
     - Update/add tests in `crates/gui/farhelm-gui/src/session_pane/header_tests.rs` verifying disabled state, tooltips,
       accessible names, and re-enabling when stepping away from `9` or `28`.
   - Run `scripts/check-gui-goldens.py` and update goldens only if an intended rendered scene changed.
   - Apply PR 2's spec and history updates in `## Spec compliance`, `### Must change`:
     - Update `R-GC548` (summary, detail, `enforced_by`) and `R-1G35Z` (summary, detail, `enforced_by`) in
       `CONTRACT/terminal-core.md`.
     - Add the `R-GC548` history entry in `spec-lore/HISTORY.md`.
   - Delete `efforts/user-experience-tweaks/cursor-invisible-on-light-background.md` and
     `efforts/user-experience-tweaks/text-size-buttons-hide-limit.md`, remove their bullets from
     `efforts/user-experience-tweaks/INDEX.md` (decrementing **Terminal and shell tabs** by 1 and **Sessions and window
     controls** by 1), and add a changelog fragment under `releasing/changelog.d/`.

3. **PR 3 (`plan/terminal-links-and-chrome-polish/03-exit-signals-reconnect-and-tab-errors`)**:
   - **Signal exit lines (`signal-exit-line-unexplained`)**:
     - Add one shared pure helper in `crates/gui/farhelm-gui/src/terminal/chrome.rs` mapping common POSIX signals whose
       numbers agree across Linux and macOS (`1` SIGHUP, `2` SIGINT, `3` SIGQUIT, `4` SIGILL, `6` SIGABRT, `8` SIGFPE,
       `9` SIGKILL with the out-of-memory hint, `11` SIGSEGV, `13` SIGPIPE, `14` SIGALRM, `15` SIGTERM) into
       plain-English descriptions that still include `(signal N)`, falling back to bare numeric wording for any other
       signal number (including OS-divergent numbers such as 10/12/16+).
     - In `crates/gui/farhelm-gui/src/terminal/attached.rs`, when rendering the exit line for the main agent terminal
       (`self.target.tab.is_none()`), check the session's `SessionRow` in `session::current_store(cx)` matching
       `row.info.annotation.as_deref()` against `farhelm_proto::STOP_ANNOTATION`,
       `farhelm_proto::STOP_BEFORE_START_ANNOTATION`, and `farhelm_proto::LEGACY_STOP_BEFORE_START_ANNOTATION` (the same
       three `EndedGlyph::of` recognizes in `session_list/status.rs`, never raw string literals) when `row.info.status`
       is `SessionStatus::Exited { .. }`:
       - With a known exit code (`ExitState::Code(code)`), keep the code (`R-RSKP3`):
         `"Process exited with status {code} — stopped by user"` for `STOP_ANNOTATION`, or
         `"Process exited with status {code} — stopped before it finished starting"` for both
         `STOP_BEFORE_START_ANNOTATION` and `LEGACY_STOP_BEFORE_START_ANNOTATION`.
       - With a signal (`ExitState::Signal(_)`), replace the bare signal: `"Stopped by user"` for `STOP_ANNOTATION`, or
         `"Stopped before it finished starting"` for both `STOP_BEFORE_START_ANNOTATION` and
         `LEGACY_STOP_BEFORE_START_ANNOTATION`.
       - Without a stop annotation (or on shell tabs), format `ExitState::Signal` with the shared portable-signal helper
         and keep `ExitState::Code(code)` as `"Process exited with status {code}"`. Keep existing `Hold::Everything`
         (Delete) and `Hold::ReconnectCard` (Restart) behavior unchanged.
     - In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, format
       `Item::Exited { code: None, signal: Some(signal) }` using the same shared portable-signal helper (without
       modifying `refresh_rows` or rewriting historical transcript rows from session-row annotations).
     - Update `attached/tests.rs` (around line 1348) and add unit/GUI tests in `attached/tests.rs` and
       `direct_agent/tests.rs` covering stop annotations (including `LEGACY_STOP_BEFORE_START_ANNOTATION` with both a
       signal exit and a code exit), `ExitState::Signal` and `ExitState::Code`, signal 9 (with OOM hint), signal 15, and
       non-portable signal numbers (e.g. 30).
   - **Manual Reconnect progress (`reconnect-press-shows-no-progress`)**:
     - Keep `DirectAgentView` untouched (`DirectAgentView::activity_state` already shows `"Connecting…"` in the prompt
       area during a manual reconnect, and `chrome::status_line` stays `None`).
     - In `crates/gui/farhelm-gui/src/terminal/attached.rs`, derive a dedicated accessor (no new `manual_reconnect`
       boolean field) returning `true` when
       `!self.retired && self.fault.is_none() && self.recovery.is_none() && self.committed.is_some() && !self.live && matches!(self.stream, StreamState::Attaching | StreamState::Attached(_))`.
       Because `recovering()` always sets `self.recovery`, an automatic reconnect or protocol-fault restart during
       replay immediately suppresses the band so it never appears beside the reconnect card (`R-48MNQ`).
     - Render that band using `Banner::neutral()` (`components/banner.rs`) reading `"Reconnecting…"` with its own
       element ID distinct from `STATUS_BANNER_ID`, `Role::Status` and an accessible name (`R-R6TZG`), and no
       **Reconnect** button. Hide it under `Hold::Everything` just like the red band, and count it in
       `AttachedTerminal::placement`'s `band` calculation so `lift_rows` accounts for its height cleanly.
     - Update `attached/tests.rs::reconnect_after_the_stream_error_attaches_a_fresh_stream` and add tests in
       `attached/tests.rs` verifying the neutral `"Reconnecting…"` band appears after pressing Reconnect (after a stall
       detach, a refusal after a screen was shown, and the protocol-fault cap), has no Reconnect button, shows no
       automatic retry card, disappears as soon as replay goes live, and gives way cleanly to the reconnect card alone
       if an unreadable message arrives during replay (`R-48MNQ`).
   - **Dismissible tab-close lines (`failed-tab-close-names-internal-id`)**:
     - Reuse the shared dismissible outcome-line layout helper in `crates/gui/farhelm-gui/src/session_list/outcome.rs`
       (added by `session-errors-and-retry.md` PR 1) from `TerminalSet::refusals`
       (`crates/gui/farhelm-gui/src/terminal/set.rs`), widening that helper only by what tab-close lines need (the
       `OpKey`, label, and an optional post-dismiss hook that removes any matching pending `refused_closes` entry for
       `tab_id` so switching away afterward does not re-post the dismissed refusal as a window notice). Preserve its
       `ActionFrame::shown_before_press(cx)` guard (`R-G9KB0`), rendered-content check excluding `ReplyBound::seen`,
       double-click swallow guard across whatever moves into the line's place (another refusal/waiting line, the
       terminal, a chat, or the recovery card in `beside_card`, `R-6V6DF`), and focus-home return (`R-S0XCJ`).
     - While `TerminalSet` is inert (dimmed under the unreachable-host card), draw tab-close refusal/waiting lines
       **without** the **Dismiss** button (`R-WHJ9X`).
     - Add tests in `crates/gui/farhelm-gui/src/terminal/set/tests.rs` verifying dismissing a refusal line, dismissing a
       20-second waiting line (including after `ReplyBound::seen` updates), stale-frame guard when a newer refusal
       replaces an older one, no Dismiss button while inert (and Dismiss returning when the host does), double-click
       swallowing over another line, over the terminal, over a chat, and over the recovery card (`beside_card`), focus
       return when Dismiss was focused, and no duplicate window notice after dismissal.
   - **Plain New terminal error wording (`failed-new-terminal-message-unclear`)**:
     - Extract one shared unreadable-terminal classification helper used by both `host_attach_refusal`
       (`crates/farhelm-supervisor/src/service/handlers.rs`, preserving its exact `R-YP71A` attach wording and
       `lasting_refusal` behavior under `R-JARWN` / `R-W8BNX`) and `Supervisor::open_tab`
       (`crates/farhelm-supervisor/src/service/core.rs`) for `Liveness::Unavailable { reason, .. }` on a terminal:
       - Check `Unavailability::NotScanned(ScanFailure::UnsafeFolder(problem))` first and show its own repair text
         without `"Try again shortly."` (`R-HVSQB`, `R-9K9QQ`).
       - Check `LaunchRecovery::FolderUnreadable` next and say Farhelm is still checking which terminal belongs to this
         session (`R-WQRM7`).
       - Then check `reason.may_pass()` (`"Try again shortly."`) and `reason.is_from_newer_version()`
         (`"Update Farhelm on this host."`).
       - For all remaining lasting unreadable reasons, lead with the plain cause naming `"this session's terminal"`
         (never `"agent terminal host"`, `R-6GBV1`, and never `"the agent"`, since the session can be a shell,
         `R-6PA0Z`), say `"The program in it may still be running."` (`R-X6EM7`), **never** advise Restart (`R-NNGTQ`),
         and offer Delete only under `host_attach_refusal`'s existing identified-or-adopted condition
         (`"You can delete the session if Farhelm can verify the terminal and all open tabs. This ends the program and the tabs too."`),
         otherwise saying `"Farhelm can't confirm this terminal belongs to the session."`.
     - In `crates/farhelm-supervisor/src/service/core.rs` (`open_tab`):
       - Log `session_id` via `tracing::warn!` on `open_tab`'s own refusals (`R-YNDD0`, `R-X0VQ2`, `R-RJVZX`).
       - Reword `"no such session: <id>"` in `open_tab` to `"This session no longer exists."`
       - Rewrite `restart_first` to `"This session has no terminals to add a tab to. Restart the session first."`
       - Rewrite `Link::Connecting` and `Link::Unavailable` for direct agents to drop `"for session <id>"` and the
         repeated `"Farhelm couldn't open a terminal tab"` prefix, leading with the plain cause and existing advice
         (direct-agent branches may keep saying `"agent"`, since they never apply to a shell).
     - In `crates/farhelm-supervisor/src/service/core/host_tabs.rs` (`unwind_unstarted_tab` and
       `discard_failed_host_tab`, sharing one small cleanup-tail helper), translating the shared typed errors here
       rather than rewording them (`SpawnError`, `AdoptError`, `HostTerminal::probe`, and `HostsDirError` also serve
       creates, Restarts, direct agents, and logs, so their own texts stay):
       - Stop prefixing refusals with `"could not open a terminal tab for session <id>: "` and drop raw `tab_id`, socket
         paths, `"terminal host"` wording (`R-6GBV1`), and raw `{why}`/`{why:#}` sweep errors (which can carry systemd
         scope names containing the tab ID) from user-facing refusals, logging `session_id`, `tab_id`, socket path, and
         full error chain via `tracing::warn!` in **both** the clean-unwind (`left_behind.is_empty()`) and
         incomplete-unwind branches (`R-YNDD0`, `R-X0VQ2`).
       - For the refusal, use `Unavailability::tab_problem()` for a terminal that can't be adopted or checked,
         `HostsDirError::unsafe_folder()` for an unsafe folder (still naming the folder to repair), and plain words for
         each `SpawnError` case without `MayRemain`'s socket path, logging the full chain.
       - Say `"terminal"` where user-facing tab errors say `"terminal host"` (start, connect, record, and dead-shell
         messages). When cleanup cannot be confirmed, still name what may remain in plain words — the new terminal, its
         processes, or both — and keep saying that deleting the session may still end it when Farhelm keeps its record
         (`R-QM9QE`, `R-0P9G7`, `R-BTB50`).
     - Update/add tests in `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`,
       `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`, and (if any assert exact strings)
       `crates/farhelm/tests/e2e/` covering unsafe folder (both on an existing unreadable terminal and found while
       choosing the new terminal's socket), `LaunchRecovery::FolderUnreadable`, passing unavailability, newer version,
       lasting identified vs unidentified unreadable terminal (verifying program-neutral wording and no Restart advice),
       failed adoption, failed post-start cleanup (`discard_failed_host_tab`), and confirming no internal session/tab
       IDs, socket paths, or `"terminal host"` appear in `open_tab` refusals.
   - Apply PR 3's spec, manifest, and history updates in `## Spec compliance`, `### Must change`:
     - Update `R-X2Z4P` and `R-DQE5Y` in `CONTRACT/terminal-core.md`.
     - Update `R-ZKTPS` in `CONTRACT/session-status-row.md` and pin `"R-ZKTPS"` and `"R-RSKP3"` in `implements_rules` of
       `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`.
     - Update `R-W9PAV` in `CONTRACT/terminal-tabs.md`.
     - Update `R-0AM7N` in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`.
     - Update `R-6V6DF` in `CONTRACT/keyboard-focus.md` (as an insertion after `(R-FYHV7)`).
     - Add the `(R-W9PAV, R-6V6DF)` entry in `spec-lore/HISTORY.md`.
   - Delete `efforts/user-experience-tweaks/signal-exit-line-unexplained.md`,
     `efforts/user-experience-tweaks/reconnect-press-shows-no-progress.md`,
     `efforts/user-experience-tweaks/failed-tab-close-names-internal-id.md`, and
     `efforts/user-experience-tweaks/failed-new-terminal-message-unclear.md`, remove their bullets from
     `efforts/user-experience-tweaks/INDEX.md` (decrementing **Terminal and shell tabs** by 4), and add a changelog
     fragment under `releasing/changelog.d/`.

4. **PR 4 (`plan/terminal-links-and-chrome-polish/04-attachment-copy-save-and-tunnel-errors`)**:
   - **Direct-agent interrupted attachment wording (`failed-attachment-talks-of-paths`)**:
     - In `crates/gui/farhelm-gui/src/terminal/attachments.rs`, add `kind: StreamKind` to `Interrupted` (populated from
       `self.kind` in `Attachments::hand_over`), pass `upload.kind` to `interrupted_line`, and use
       `" was interrupted — couldn't confirm whether it uploaded, and nothing was added to the draft"` for
       `StreamKind::DirectAgent` (matching `failure_line`), keeping `", and no path was inserted"` for
       `StreamKind::Grid`.
     - Add a test in `crates/gui/farhelm-gui/src/terminal/attachments/tests.rs` (and/or `direct_agent/tests.rs`)
       verifying an interrupted sent upload carried into a direct-agent chat uses the draft wording while a terminal
       upload keeps the path wording.
   - **File name on copy-contents failures (`download-failure-names-no-file`)**:
     - In `crates/gui/farhelm-gui/src/notices.rs`, add
       `InterruptedCopy::file_line(&self, id: impl Into<ElementId>) -> HostSentence` matching `EndedDownload::file_line`
       (`"File: "` + escaped `self.file`, `R-KBW56`).
     - In `crates/gui/farhelm-gui/src/terminal/files/download.rs`, update `Status::words()` so both
       `Notice::DownloadEnded(ended)` and `Notice::CopyInterrupted(copy)` produce the separate `File: <name>` second
       line and combined accessible name (updating `Status::words()`'s doc comment).
     - Add/update tests in `crates/gui/farhelm-gui/src/terminal/files/tests.rs` and
       `crates/gui/farhelm-gui/src/direct_agent/tests.rs` verifying failed contents copies show the file name on the
       status line in both a terminal and a direct-agent chat (including after a download failure leaves and restores a
       replaced copy failure).
   - **Local Downloads save error wording (`local-save-error-omits-computer`)**:
     - In `crates/farhelm-helm/src/downloads.rs`, return quarantine-mark, companion-check, and verify/removal failures
       from `NativeSave::publish` unchanged, whatever their `ErrorKind` (`R-4NRBB`). Do not rely only on a wrapped error
       type inside `io::Error`: when cleanup also fails, `StagedStream` (`remove_after_failure` in
       `crates/farhelm-common/src/files.rs`) rebuilds the `io::Error` from its text and drops the inner type. Record in
       a local `Cell<bool>` in `publish` that a mark or verify step failed, and skip `local_save_error` when it is set.
       Leave remote `download.recv()` errors and `"the app is quitting"` refusals untouched.
     - Add `local_save_error(error: std::io::Error) -> anyhow::Error` applied to local filesystem errors in
       `NativeSave::create`, `NativeSave::write_chunk`, and `NativeSave::publish` (not called for a quarantine failure,
       above):
       - `ErrorKind::StorageFull`: `"couldn't save to Downloads on this computer: the disk is full"`.
       - `ErrorKind::PermissionDenied`: on macOS (`#[cfg(target_os = "macos")]`),
         `"couldn't save to Downloads on this computer: permission denied. Check System Settings → Privacy & Security → Files and Folders to allow Farhelm access to Downloads."`;
         on other OSes, `"couldn't save to Downloads on this computer: permission denied"`.
       - Other local `io::Error`: `"couldn't save to Downloads on this computer: {detail}"`, where `NativeSave::create`
         uses the error's kind or inner OS error (never `tempfile`'s path-bearing message, so hidden
         `.farhelm-download-*` staging paths never appear).
     - Keep `crate::refusal` status mapping unchanged (`ErrorKind::Internal` / 500 for local I/O errors) and preserve
       existing cleanup failure context if cleanup also fails: keep `write_chunk`'s `"download cleanup failed"` context,
       and when `StagedStream` has folded a `"; could not remove …"` note into the error, append that note after the
       plain sentence for every `ErrorKind` (a hidden staging path may appear only in such a note, where it says what
       was left behind).
     - Add unit tests in `crates/farhelm-helm/src/downloads.rs` testing `StorageFull`, `PermissionDenied` (checking the
       macOS System Settings hint on macOS), an injected write/publish `FaultSeam` error, staging-folder creation error
       omitting `.farhelm-download-`, a quarantine mark failure, a failed post-verify removal whose `ErrorKind` is
       `PermissionDenied` preserving its existing quarantine wording (`R-4NRBB`), a mark failure on the reserved name
       with `ErrorKind::PermissionDenied` whose empty-file removal also fails (keeping both the quarantine wording and
       the name of the file left behind), and a `PermissionDenied` rename failure whose empty-file removal also fails.
   - **Tunnel open error context and no "helm" jargon (`failed-tunnel-open-names-no-link`)**:
     - In `crates/farhelm-helm/src/tunnels.rs` (`open_from`), replace `"the helm is shutting down"` with
       `"Farhelm is shutting down"` (updating fake-reply strings in GUI tests if needed, and leaving existing close
       failures `"not connected to the helm"` in `terminal/tunnels.rs` unchanged for consistency with Settings).
     - In `crates/gui/farhelm-gui/src/terminal/tunnels.rs`:
       - Extract `port: u16` via `tunnel_port(&url)` in `send_open` and pass it through `start` to `settled` (no extra
         field on `Tunnels` and no URL sanitizer, since a `u16` can never carry credentials, paths, or queries).
       - Add `Failure::Open { port: u16, reason: HostText }` alongside `Failure::Close` and `Failure::Said`.
       - Change `Tunnels::notice(&self, cx: &App)` to return `HostSentence` lines (`R-N9C6S`) instead of concatenating
         app words and host text into one `HostText`: render `Failure::Open` as
         `HostSentence::new(id).text(format!("Couldn't open port {port} on ")).host(&host).text(": ").host(&reason)`
         (omitting `" on "` and `.host(&host)` when no host name is known), and render `Failure::Close` with separate
         host segments as well.
     - Update `attached/tests.rs::a_tunnel_open_refused_while_another_session_is_open_shows_on_return` and
       `direct_agent/tests.rs` tunnel-refusal tests for the new `HostSentence` return type and open-failure wording, and
       add a test with a right-to-left host name and right-to-left reason confirming each is its own isolated host part
       (`R-N9C6S`).
   - Apply PR 4's spec updates in `## Spec compliance`, `### Must change`:
     - Update `R-NY7J3` in `CONTRACT/file-links.md` (summary, detail, `enforced_by`).
   - Delete `efforts/user-experience-tweaks/failed-attachment-talks-of-paths.md`,
     `efforts/user-experience-tweaks/download-failure-names-no-file.md`,
     `efforts/user-experience-tweaks/local-save-error-omits-computer.md`, and
     `efforts/user-experience-tweaks/failed-tunnel-open-names-no-link.md`, remove their bullets from
     `efforts/user-experience-tweaks/INDEX.md` (decrementing **Prompts and forms** by 1, **Files and attachments** by 2,
     and **Tunnels** by 1), remove this plan's `TODO.md` entry, and add a changelog fragment under
     `releasing/changelog.d/`.

5. All planned tests, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
   `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
   `python3 releasing/check-changelog.py format`, `dprint check`, `python3 -B scripts/todo-picker.py check`, the per-PR
   `gpt-6.3-astra` (`medium`) code reviews, the step 11 whole-stack spec-compliance review, and the step 11 holistic
   user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) pass.

## Decisions already made

- **Scope from triage**: Keep all thirteen assigned findings focused, unambiguous, and proportional. Drop unnecessary
  machinery and out-of-scope extras: do not add speculative second `stat` calls for git diff `a/`/`b/` prefixes; do not
  duplicate hovered-link underline contrast (already handled by `terminal-input-and-scroll.md` PR 2); do not add new
  `FocusHandle` plumbing for text-size buttons; do not add a `manual_reconnect: bool` flag or touch `DirectAgentView`
  for Reconnect progress (`DirectAgentView::activity_state` already shows `"Connecting…"` in the prompt area); do not
  rewrite historical `Item::Exited` rows in `direct_agent/transcript.rs` from session-row annotations; do not add a URL
  sanitizer for tunnel opens (`tunnel_port(&url)` already gives a `u16` port); leave existing
  `"not connected to the helm"` close failures in `terminal/tunnels.rs` consistent with Settings; and narrow
  `failed-tab-close-names-internal-id` and `failed-attachment-talks-of-paths` to their remaining unfixed halves on
  `main`.
- **Theme-only cursor contrast (`R-GC548`)**: Continue ignoring program-set OSC 12 cursor colors; swap only between the
  theme's own `(TERMINAL.cursor, TERMINAL.cursor_accent)` pair using `colors::contrasting_ink` and `TerminalElement`'s
  cell-background lookup helper from `terminal-input-and-scroll.md` PR 2.
- **No-workhorse mode**: Explicitly chosen. Do not use `scode-galaxy-brain` or `scode-model-routing`; stop
  `scode-galaxy-brain` if already active.
- **Per-PR review gate**: Option 4 — a single fresh-context agent with the general charter on **`gpt-6.3-astra` at
  `medium` reasoning effort** (no skill) before finishing each PR.
- **Release note**: `No release note needed.` (settled).
- **Effort brief discipline**: This is an ordinary code plan linked to `efforts/user-experience-tweaks.md`. Leave the
  brief itself (`efforts/user-experience-tweaks.md`) untouched for plan review: do **not** edit `Status:`, direction,
  existing decisions, `## Review of ...`, or file new TODOs. Reassess the effort and recommend next steps in the
  delivery report (`plans/.agents/executing.md`, "Executing one plan", step 11).
- **Docs boundary**: Do **not** edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Leave an optional factual
  pointer note in `website/docs-notes.d/` only if a non-obvious nuance would otherwise be missed from the diff and
  `CONTRACT/`.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions**: The thirteen assigned findings from `efforts/user-experience-tweaks/`
  (`bracketed-file-paths-never-link.md`, `path-touching-text-never-links.md`, `path-with-line-range-never-links.md`,
  `cursor-invisible-on-light-background.md`, `text-size-buttons-hide-limit.md`, `signal-exit-line-unexplained.md`,
  `reconnect-press-shows-no-progress.md`, `failed-tab-close-names-internal-id.md`,
  `failed-new-terminal-message-unclear.md`, `failed-attachment-talks-of-paths.md`, `download-failure-names-no-file.md`,
  `local-save-error-omits-computer.md`, `failed-tunnel-open-names-no-link.md`) and the settled planning decisions above
  (focused scope, no-workhorse mode, `gpt-6.3-astra` `medium` review gate, `No release note needed.`).
- **Binding repository constraints**:
  - `CONTRACT/global.md` (`R-0GZCQ`, `R-X0VQ2`, `R-KJ5VF`, `R-DCCV6`, `R-VVQ91`, `R-BN9KY`) and `CONTRACT/security.md`
    (`R-07RYQ`)
  - `CONTRACT/file-links.md` (`R-0XTTT`, `R-57YR9`, `R-N67K8`, `R-7RD79`, `R-017WP`, `R-9DENH`, `R-1TGWM`, `R-F53V8`,
    `R-FAJVX`, `R-KBW56`, `R-M10FN`, `R-9XT34`, `R-NY7J3`, `R-4NRBB`)
  - `crates/gui/farhelm-grid-model/CONTRACT.md` (`R-NGDBY`, `R-2F1VQ`, `R-E1B0S`, `R-H06PD`, `R-1A6GH`, `R-D3RVW`,
    `R-PZBP1`, `R-V6974`) and `INTERNALS.md` (`R-1ZDXK`)
  - `CONTRACT/terminal-core.md` (`R-6GBV1`, `R-H9Y9G`, `R-J1KKS`, `R-GC548`, `R-1G35Z`, `R-H6KZ6`, `R-7BF1B`, `R-DQE5Y`,
    `R-QT6HH`, `R-X2Z4P`, `R-13JEK`, `R-F6GJV`, `R-QX3VH`, `R-7VNHE`)
  - `CONTRACT/terminal-tabs.md` (`R-X6VMT`, `R-Y7VXX`, `R-Z6GFB`, `R-W9PAV`, `R-Z8SP5`, `R-J2AWW`)
  - `CONTRACT/session-view.md` (`R-48MNQ`, `R-RSRBF`, `R-WHJ9X`, `R-S4T8H`, `R-ZW3YM`)
  - `CONTRACT/direct-agents.md` (`R-0STE1`, `R-0HQSX`, `R-Q52B9`), `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`
    (`R-48NJ4`, `R-CZFGC`, `R-F20D9`, `R-MVNCQ`, `R-XJGTX`), and `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
    (`R-1S9PD`, `R-7Q1B1`, `R-9AFFA`)
  - `CONTRACT/session-status-row.md` (`R-ZKTPS`, `R-RSKP3`), `CONTRACT/session-creation.md` (`R-6PA0Z`), and
    `CONTRACT/sessions-lifecycle.md` (`R-FYHV7`)
  - `CONTRACT/notifications-notices.md` (`R-W9SPS`)
  - `CONTRACT/attachments.md` (`R-PGWZB`, `R-EDBS2`, `R-DYVZK`, `R-632BV`)
  - `CONTRACT/open-url-and-tunnels.md` (`R-14Z7Z`, `R-SGXW9`, `R-WD0ER`)
  - `CONTRACT/keyboard-focus.md` (`R-6V6DF`, `R-S0XCJ`, `R-KE5VJ`, `R-1AA63`, `R-R6TZG`)
  - `CONTRACT/helm-connection.md` (`R-G9KB0`)
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-N9C6S`, `R-V21EK`, `R-7KPFS`, `R-BHA03`, `R-NJES0`)
  - `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (`R-WNZFC`, `R-KG94Z`, `R-MGAHC`, `R-QN2WF`, `R-CSP8M`, `R-A84PB`,
    `R-GJ3JZ`, `R-5Q508`, `R-QGTVP`) and `INTERNALS.md` (`R-6YTCT`, `R-G4KWT`, `R-X7G70`)
  - `crates/farhelm-proto/CONTRACT.md` (`R-JARWN`) and `crates/farhelm-proto/src/gui_api/CONTRACT.md` (`R-2VD3M`,
    `R-W8BNX`)
  - `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-V5WP6`, `R-53H0K`, `R-HNHN8`)
  - `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-0AM7N`)
  - `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (`R-9K9QQ`, `R-0P9G7`, `R-BTB50`), `hosts/terminal/CONTRACT.md`
    (`R-NNGTQ`), `grid/CONTRACT.md` (`R-YP71A`), `launch/CONTRACT.md` (`R-V9P78`, `R-VJNMX`), `service/core/CONTRACT.md`
    (`R-RASGT`, `R-3J0VK`), `service/core/host_launch/CONTRACT.md` (`R-HHQBD`, `R-QM9QE`, `R-KX4TH`, `R-S9BQ7`),
    `service/core/host_handover/CONTRACT.md` (`R-6EKEX`, `R-WQRM7`), and `service/core/host_handover/INTERNALS.md`
    (`R-HVSQB`)
  - `crates/terminal-host/CONTRACT.md` (`R-X6EM7`, `R-66XZH`, `R-906SP`, `R-57NB0`, `R-EPFWC`, `R-MAH6H`, `R-F9ZKP`,
    `R-AY60M`) and `crates/terminal-host/SPEC.md`
  - `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-ESSR9`, `R-SH24Q`, `R-KE4A4`, `R-056D0`) and
    `crates/farhelm-helm/INTERNALS.md` (`R-CMWST`)
  - `crates/farhelm-terminal-emulator/INTERNALS.md` (`R-5XHEA`)
  - `INTERNALS.md` (`R-48XTJ`, `R-YNDD0`, `R-RJVZX`, `R-WT484`, `R-F64VS`, `R-4DGJ9`, `R-SMCM7`)
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation"; and `website/AGENTS.md`,
    "Regular changes do not edit docs pages".
- **Planner-proposed implementation choices**:
  - Slicing the thirteen items into four theme-coherent PRs so each PR touches one focused subsystem boundary and is
    independently reviewable (PR 1: pure grid-model path parsing; PR 2: terminal cursor + text-size limit controls; PR
    3: exit signals, manual reconnect progress, tab-close dismiss, and supervisor `open_tab` wording; PR 4: attachment,
    file copy, local download save, and tunnel open error clarity).
  - Sharing one pure POSIX-portable signal description helper in `terminal/chrome.rs` across `terminal/attached.rs` and
    `direct_agent/transcript.rs` rather than maintaining two separate signal tables.
  - Using `port: u16` from `tunnel_port(&url)` for `Failure::Open` in `terminal/tunnels.rs` and rendering `notice` as
    `HostSentence` lines (`R-N9C6S`), eliminating any URL sanitizer while keeping host text and reasons isolated.

### Existing mechanisms reused and generalized

- **`farhelm_grid_model::paths` and `is_box_or_block` (`U+2500..=U+259F`)**: Extend the existing `path_tokens`,
  `without_location`, `ends_chunk`, `text_links_in_excerpt`, and `cut_path_link` in
  `crates/gui/farhelm-grid-model/src/paths.rs` instead of introducing a second path parser; keep `text_links` and
  `GridModel::path_links` sharing the exact same rules (`R-NGDBY`).
- **`farhelm_grid_model::colors::contrasting_ink` and `TerminalElement`'s cell-background helper** (from
  `terminal-input-and-scroll.md` PR 2): Reuse both directly inside `TerminalElement::paint_cursor` with
  `(TERMINAL.cursor, TERMINAL.cursor_accent)`, keeping zero palette constants in `colors.rs` (`R-5XHEA`).
- **`components::unavailable_name`, `IconButton::disabled`, and `Banner::neutral`** (with `shared-control-feedback.md`'s
  `.keeps_focus_on_press()` and disabled-click hover help): Reuse directly in `terminal/text_size.rs` and
  `terminal/attached.rs`.
- **`terminal/chrome.rs`**: Reuse the shared stream-chrome module for the portable signal description helper so
  `AttachedTerminal` and `direct_agent/transcript.rs` share one signal table, while deriving `AttachedTerminal`'s
  neutral `"Reconnecting…"` band directly from existing fields (keeping `chrome::status_line` untouched).
- **`session_list/outcome.rs` dismissible outcome-line helper** (from `session-errors-and-retry.md` PR 1): Reuse (and
  widen by `OpKey` / post-dismiss callback if needed) from `TerminalSet::refusals` instead of duplicating
  `ActionFrame::shown_before_press`, rendered-content comparison without `ReplyBound::seen`, and the double-click
  swallow guard in `set.rs`.
- **`host_attach_refusal` (`crates/farhelm-supervisor/src/service/handlers.rs`) and a shared cleanup-tail helper
  (`host_tabs.rs`)**: Share unreadable-terminal classification between `host_attach_refusal` and `Supervisor::open_tab`,
  and share the plain cleanup tail between `unwind_unstarted_tab` and `discard_failed_host_tab`, translating shared
  typed errors (`SpawnError`, `AdoptError`, `HostTerminal::probe`, `HostsDirError`) in `host_tabs.rs` using
  `Unavailability::tab_problem()` and `HostsDirError::unsafe_folder()`.
- **`farhelm_proto::{STOP_ANNOTATION, STOP_BEFORE_START_ANNOTATION, LEGACY_STOP_BEFORE_START_ANNOTATION}`**: Reuse the
  same three constants `EndedGlyph::of` in `session_list/status.rs` recognizes instead of comparing raw string literals.
- **`Status::words()` and `EndedDownload::file_line`** (`crates/gui/farhelm-gui/src/terminal/files/download.rs`,
  `notices.rs`): Reuse the existing two-line status layout for `Notice::CopyInterrupted` by adding
  `InterruptedCopy::file_line`.
- **`tunnel_port(&url)` (`crates/gui/farhelm-grid-model/src/links.rs`) and `HostSentence`**: Reuse the existing loopback
  port parser and `HostSentence` builder (`R-N9C6S`) in `crates/gui/farhelm-gui/src/terminal/tunnels.rs`.

### PR slicing (4 PRs, linear stack)

1. **PR 1 (`plan/terminal-links-and-chrome-polish/01-terminal-file-path-linking`)**:
   - `crates/gui/farhelm-grid-model/src/paths.rs`, `crates/gui/farhelm-grid-model/tests/paths.rs`: `is_box_or_block`
     predicate (`U+2500`–`U+259F`), bounded internal `(...)` / `[...]` preservation (touching path text on both sides
     and non-path contents), cut-excerpt safety at brackets (`text_links_in_excerpt`), bracket-aware tail width in
     `cut_path_link` (`R-1ZDXK`), `=` flag/assignment prefix skipping with post-advance scheme/`//` refusal,
     `:line-line` / `:line:col-line:col` / `#L` range stripping, and updates to the two existing divider tests whose
     box-drawing cases change.
   - Spec edits: `crates/gui/farhelm-grid-model/CONTRACT.md` (`R-E1B0S`), `crates/gui/farhelm-grid-model/INTERNALS.md`
     (`R-1ZDXK`), `CONTRACT/file-links.md` (`R-N67K8`, `R-1TGWM`).
   - Remove the three resolved path-linking finding files from `efforts/user-experience-tweaks/` and update `INDEX.md`;
     add a changelog fragment.

2. **PR 2 (`plan/terminal-links-and-chrome-polish/02-cursor-contrast-and-text-size-limits`)**:
   - `crates/gui/farhelm-gui/src/terminal.rs`, `crates/gui/farhelm-gui/src/terminal/tests.rs`: contrasting cursor and
     block glyph colors via `colors::contrasting_ink` and `TerminalElement`'s cell-background helper over
     `(TERMINAL.cursor, TERMINAL.cursor_accent)`.
   - `crates/gui/farhelm-gui/src/terminal/text_size.rs`, `crates/gui/farhelm-gui/src/session_pane/header_tests.rs`:
     disable `−` at `9` and `+` at `28` with `"Smallest text size"` / `"Largest text size"` tooltip and accessible name.
   - Verify GUI goldens (`scripts/check-gui-goldens.py`) and update only if an intended scene changed.
   - Spec and history edits: `CONTRACT/terminal-core.md` (`R-GC548`, `R-1G35Z`), `spec-lore/HISTORY.md` (`R-GC548`).
   - Remove the two resolved finding files from `efforts/user-experience-tweaks/` and update `INDEX.md`; add a changelog
     fragment.

3. **PR 3 (`plan/terminal-links-and-chrome-polish/03-exit-signals-reconnect-and-tab-errors`)**:
   - `crates/gui/farhelm-gui/src/terminal/chrome.rs`, `crates/gui/farhelm-gui/src/terminal/attached.rs`,
     `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`,
     `crates/gui/farhelm-gui/src/direct_agent/tests.rs`: shared portable signal descriptions, main-terminal
     stop-annotation exit line matching all three stop constants (preserving known exit codes per `R-RSKP3`), and
     derived neutral `"Reconnecting…"` band on `AttachedTerminal` (no tracked boolean, no `DirectAgentView` changes).
   - `crates/gui/farhelm-gui/src/session_list/outcome.rs`, `crates/gui/farhelm-gui/src/terminal/set.rs`,
     `crates/gui/farhelm-gui/src/terminal/set/tests.rs`: dismissible tab-close refusal/waiting lines reusing the shared
     outcome-line helper, withheld while inert (`R-WHJ9X`), with `refused_closes` cleanup and full double-click
     protection including over `beside_card` and chats (`R-6V6DF`).
   - `crates/farhelm-supervisor/src/service/handlers.rs`, `crates/farhelm-supervisor/src/service/core.rs`,
     `crates/farhelm-supervisor/src/service/core/host_tabs.rs`,
     `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`,
     `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`: shared unreadable-terminal helper with
     `host_attach_refusal` using program-neutral wording (`R-6PA0Z`), plain ID-free `open_tab` / `unwind_unstarted_tab`
     / `discard_failed_host_tab` refusals translating shared typed errors (`SpawnError`, `AdoptError`,
     `HostTerminal::probe`, `HostsDirError`) in `host_tabs.rs` with structured `tracing::warn!` logging on every branch
     and plain leftover naming (`R-6GBV1`, `R-QM9QE`, `R-NNGTQ`, `R-YNDD0`).
   - Spec, manifest, and history edits: `CONTRACT/terminal-core.md` (`R-X2Z4P`, `R-DQE5Y`),
     `CONTRACT/session-status-row.md` (`R-ZKTPS`), `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (pin `"R-ZKTPS"`
     and `"R-RSKP3"` in `implements_rules`), `CONTRACT/terminal-tabs.md` (`R-W9PAV`),
     `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-0AM7N`), `CONTRACT/keyboard-focus.md` (`R-6V6DF`),
     `spec-lore/HISTORY.md` (`R-W9PAV`, `R-6V6DF`).
   - Remove the four resolved finding files from `efforts/user-experience-tweaks/` and update `INDEX.md`; add a
     changelog fragment.

4. **PR 4 (`plan/terminal-links-and-chrome-polish/04-attachment-copy-save-and-tunnel-errors`)**:
   - `crates/gui/farhelm-gui/src/terminal/attachments.rs`, `crates/gui/farhelm-gui/src/terminal/attachments/tests.rs`:
     carry `StreamKind` on `Interrupted` in `Attachments::hand_over` so direct-agent chat interruptions say
     `", and nothing was added to the draft"`.
   - `crates/gui/farhelm-gui/src/notices.rs`, `crates/gui/farhelm-gui/src/terminal/files/download.rs`,
     `crates/gui/farhelm-gui/src/terminal/files/copy.rs`, `crates/gui/farhelm-gui/src/terminal/files/tests.rs`,
     `crates/gui/farhelm-gui/src/direct_agent/tests.rs`: add `InterruptedCopy::file_line` and display it on the file
     status line for failed contents copies.
   - `crates/farhelm-helm/src/downloads.rs`: quarantine mark/verify/removal failures returned unchanged even on double
     failure (tracked via a local `Cell<bool>` in `publish`, `R-4NRBB`), plus `local_save_error` on
     `NativeSave::{create, write_chunk, publish}` naming Downloads on this computer (full disk, permission denied with
     macOS System Settings hint, and generic prefix omitting `.farhelm-download-*`) while appending folded
     `"; could not remove …"` cleanup notes on every `ErrorKind`.
   - `crates/farhelm-helm/src/tunnels.rs`, `crates/gui/farhelm-gui/src/terminal/tunnels.rs`,
     `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`, `crates/gui/farhelm-gui/src/direct_agent/tests.rs`:
     `"Farhelm is shutting down"` in `open_from`, `Failure::Open { port: u16, reason }` from `tunnel_port(&url)`, and
     `Tunnels::notice` returning `HostSentence` lines (`R-N9C6S`) formatting
     `"Couldn't open port {port} on {host}: {reason}"`.
   - Spec edits: `CONTRACT/file-links.md` (`R-NY7J3`).
   - Remove the four resolved finding files from `efforts/user-experience-tweaks/` and update `INDEX.md`, remove this
     plan's `TODO.md` entry, and add a changelog fragment.

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`plans/.agents/outside-files.md`, "The maintainer's settings" (run slow builds and tests on the configured SSH test
worker or boat):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- Focused Rust tests via `python3 scripts/record-test-run.py` covering `farhelm-grid-model`, `farhelm-gui`
  (`terminal::`, `session_pane::header_tests::`, `session_list::`, `direct_agent::`), `farhelm-supervisor` (`open_tab` /
  `host_terminals` / `direct_agents`), and `farhelm-helm` (`downloads::`, `tunnels::`).
- GUI golden verification (`scripts/check-gui-goldens.py`, especially after PR 2; update goldens per `plans/AGENTS.md`,
  "Trivial fixes go in the work, not the report", only if an intended scene changed).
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
new persistent storage format, a second host `stat` retry path, or a generalization the outline did not plan. A close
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

The working log is the plan's record `plan/terminal-links-and-chrome-polish` (`log.md` in the directory printed by
`cargo xtask records path plan/terminal-links-and-chrome-polish`, per `plans/.agents/outside-files.md`, "Files outside
the repository"), never a file beside the checkout.

Right after confirming the checkout and opening the claimed record (`plans/.agents/executing.md`, "Executing one plan",
steps 5–7), invoke the `agent-resumeable` skill with the resolved `log.md` path. If `log.md` already exists or open
`plan/terminal-links-and-chrome-polish/*` PRs exist, read the entire log and reconcile it against GitHub and VCS state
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
through `$scode-harness-shellout` when a required model is unavailable natively.

The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
questions and delivery reports, whole-stack spec-compliance review, and the user-facing text review), the per-PR review
gate (which keeps its demanded model and effort), and scope reassessment (at your own model and effort) are required and
exempt from any delegation ban.

## PR discipline

Build a linear stack of four reviewable draft PRs using the `jjstack` skill. Set up the stack base per
`plans/.agents/executing.md`, "Executing one plan", step 6 (`main@origin` on a fresh start, or the plan's own open PRs
rebased once onto `main@origin` on resume; never another plan's PRs; never rebase mid-stack or before delivery per steps
6, 8, and 11).

Name bookmarks `plan/terminal-links-and-chrome-polish/<nn>-<short-name>` (matching the PR slicing above). PRs stay
drafts; never mark a PR ready and never merge. If a PR in the stack (including one pushed by an earlier run) needs
correction, restructure that PR in place rather than stacking a fixup PR on top, and avoid churn across PRs. Follow
`AGENTS.md`, "Conventional Commits" and "Changelog fragments". Never edit `plans/`, `efforts/user-experience-tweaks.md`,
`website/src/content/docs/`, or `scripts/docs-shots/`. Before every push, follow `plans/.agents/executing.md`,
"Executing one plan", step 9 (confirm your claim id via `queue status`, push records before pushing the bookmark, and
log pushed commits).

## Review gate

Before finishing any PR in the stack, delegate an independent review of that PR's changes to a **single fresh-context
agent with the general charter on `gpt-6.3-astra` at `medium` reasoning effort** (Option 4 — explicit demand, no skill).
Launch natively if your harness supports `gpt-6.3-astra` at `medium` reasoning effort natively, or through
`$scode-harness-shellout` otherwise; `$scode-harness-shellout` owns the launch mechanics (never embed an ad-hoc shell
launch command).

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
effort via Antigravity per `.agents/user-facing-text-review.md`) because PRs 2, 3, and 4 add and revise user-visible
in-app wording.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run. Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with
`realpath` at run time so every harness runs the same file.

- **Status file**: `farhelm-plan-terminal-links-and-chrome-polish-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/terminal-links-and-chrome-polish` record directory.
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

Record consequential design or implementation decisions in the `plan/terminal-links-and-chrome-polish` working log
(`log.md`) as they happen, tagged `DECISION` with the alternatives considered and why you chose the one you did.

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

Wait for these plans to land on `main` before starting:

- `terminal-input-and-scroll.md` — introduces `farhelm_grid_model::colors::contrasting_ink` and `TerminalElement`'s
  cell-background lookup helper (reused by PR 2's cursor contrast fix), and touches `terminal.rs`,
  `terminal/attached.rs`, `terminal/set.rs`, and `CONTRACT/terminal-core.md` (`R-X2Z4P`).
- `shared-control-feedback.md` — updates `terminal/text_size.rs` (`.keeps_focus_on_press()`) and makes clicking
  unavailable `IconButton`s show their hover help.
- `session-errors-and-retry.md` — introduces the shared dismissible outcome-line helper in `session_list/outcome.rs` and
  updates `R-0AM7N`, `R-6V6DF`, and `spec-lore/HISTORY.md`, which PR 3 extends to tab-close refusal/waiting lines.
- `prompt-and-form-ergonomics.md` — touches `terminal/attachments.rs` and `direct_agent/transcript.rs`.
- `supervisor-session-and-checkout-copy.md` — touches `crates/farhelm-proto/src/lib.rs` (the stop annotation constants),
  `crates/farhelm-supervisor/src/service/core.rs`, `crates/farhelm-supervisor/src/service/core/host_tabs.rs`,
  `crates/farhelm-supervisor/src/service/handlers.rs`, and `CONTRACT/session-status-row.md` (`R-ZKTPS`).

## Done criterion

The goal is achieved when all four draft PRs exist in one linear stack on the step-6 base, each has passed its
`gpt-6.3-astra` (`medium`) review gate and required validation checks, all thirteen finding files are removed from
`efforts/user-experience-tweaks/` and its `INDEX.md`, this plan's `TODO.md` entry is removed in PR 4, and the latest
`## Decisions` entry (if any) is satisfied. Running the whole-stack spec-compliance review, running the holistic
user-facing text review, reassessing the effort in the report, and delivering the report are the executor's closing
steps (`plans/.agents/executing.md`, "Executing one plan", step 11); merging is the landing monitor's job.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Paths** (4 shards):
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-grid-model/src/paths.rs \
    crates/gui/farhelm-grid-model/CONTRACT.md \
    crates/gui/farhelm-grid-model/INTERNALS.md \
    crates/gui/farhelm-gui/src/terminal.rs \
    crates/gui/farhelm-gui/src/terminal/CONTRACT.md \
    crates/gui/farhelm-gui/src/terminal/text_size.rs \
    crates/gui/farhelm-gui/src/terminal/attached.rs \
    crates/gui/farhelm-gui/src/terminal/chrome.rs \
    crates/gui/farhelm-gui/src/terminal/set.rs \
    crates/gui/farhelm-gui/src/terminal/attachments.rs \
    crates/gui/farhelm-gui/src/terminal/files/copy.rs \
    crates/gui/farhelm-gui/src/terminal/files/download.rs \
    crates/gui/farhelm-gui/src/terminal/tunnels.rs \
    crates/gui/farhelm-gui/src/direct_agent/transcript.rs \
    crates/gui/farhelm-gui/src/notices.rs \
    crates/gui/farhelm-gui/src/session_list/outcome.rs \
    crates/gui/farhelm-gui/src/session_list/CONTRACT.md \
    crates/farhelm-supervisor/src/service/core.rs \
    crates/farhelm-supervisor/src/service/core/host_tabs.rs \
    crates/farhelm-supervisor/src/service/handlers.rs \
    crates/farhelm-supervisor/src/hosts/terminal.rs \
    crates/farhelm-helm/src/downloads.rs \
    crates/farhelm-helm/src/tunnels.rs \
    CONTRACT/file-links.md \
    CONTRACT/terminal-core.md \
    CONTRACT/terminal-tabs.md \
    CONTRACT/session-status-row.md \
    CONTRACT/keyboard-focus.md \
    CONTRACT/open-url-and-tunnels.md \
    CONTRACT/attachments.md
  ```
- **Product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part file-links`
  - `python3 -B scripts/spec-for --part terminal-core`
  - `python3 -B scripts/spec-for --part terminal-tabs`
  - `python3 -B scripts/spec-for --part attachments`
  - `python3 -B scripts/spec-for --part open-url-and-tunnels`
  - `python3 -B scripts/spec-for --part keyboard-focus`
  - `python3 -B scripts/spec-for --part session-view`
  - `python3 -B scripts/spec-for --part direct-agents`
  - `python3 -B scripts/spec-for --part session-status-row`
  - `python3 -B scripts/spec-for --part sessions-lifecycle`

### Must honor

- `R-0GZCQ`, `R-X0VQ2`, `R-KJ5VF`, `R-DCCV6`, `R-VVQ91`, `R-BN9KY` (`CONTRACT/global.md`), `R-07RYQ`
  (`CONTRACT/security.md`): Every failure surfaces a concrete, actionable error whose advice can work; failures that
  stop showing internal IDs log them cleanly; host text stays untrusted and escaped with no credentials or URL secrets
  exposed; no filesystem recovery machinery is added for full/unwritable disks.
- `R-0XTTT`, `R-57YR9`, `R-7RD79`, `R-017WP`, `R-9DENH`, `R-F53V8`, `R-FAJVX`, `R-KBW56`, `R-M10FN`, `R-9XT34`,
  `R-4NRBB` (`CONTRACT/file-links.md`), `R-NGDBY`, `R-2F1VQ`, `R-H06PD`, `R-1A6GH`, `R-D3RVW`, `R-PZBP1`, `R-V6974`
  (`crates/gui/farhelm-grid-model/CONTRACT.md`): Path recognition stays conservative, refuses schemes and `//` (also
  after `=`), withholds links that may continue past a cut excerpt at brackets, preserves hyperlink cell ownership and
  divider/location guards, keeps host checks silent until confirmed, keeps macOS quarantine mark/verify/removal wording
  (even on double failure) and atomic no-partial-file saving intact, and escapes all host-derived names.
- `R-6GBV1`, `R-H9Y9G`, `R-J1KKS`, `R-H6KZ6`, `R-7BF1B`, `R-QT6HH`, `R-13JEK`, `R-F6GJV`, `R-QX3VH`, `R-7VNHE`
  (`CONTRACT/terminal-core.md`), `R-WNZFC`, `R-KG94Z`, `R-MGAHC`, `R-QN2WF`, `R-CSP8M`, `R-A84PB`, `R-GJ3JZ`, `R-5Q508`,
  `R-QGTVP` (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), `R-X7G70`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), `R-2VD3M` (`crates/farhelm-proto/src/gui_api/CONTRACT.md`),
  `R-5XHEA` (`crates/farhelm-terminal-emulator/INTERNALS.md`): Terminal hosts, sockets, and internal IDs stay out of New
  terminal errors; cursor ignores OSC 12 program cursor colors; `colors.rs` holds no palette constants; text size stays
  on whole points 9–28 with fixed-width readout and unchanged shortcuts; manual Reconnect adds no automatic retry loop
  and closed tabs offer no Reconnect; download and copy share one status line with failures ahead of successes.
- `R-RSKP3` (`CONTRACT/session-status-row.md`), `R-V9P78`, `R-VJNMX`
  (`crates/farhelm-supervisor/src/launch/CONTRACT.md`): Exit codes are never guessed or dropped when paired with a stop
  annotation; the stop annotations keep the strings `supervisor-session-and-checkout-copy.md` gives them, and the legacy
  one is still recognized.
- `R-6PA0Z` (`CONTRACT/session-creation.md`): Wording in `open_tab` that also applies to Bash or Zsh uses
  program-neutral terms (`"this session's terminal"`, `"the program"`) rather than `"the agent"`.
- `R-X6VMT`, `R-Y7VXX`, `R-Z6GFB`, `R-Z8SP5`, `R-J2AWW` (`CONTRACT/terminal-tabs.md`), `R-RASGT`, `R-3J0VK`
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`), `R-HHQBD`, `R-QM9QE`, `R-KX4TH`, `R-S9BQ7`
  (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`), `R-NNGTQ`
  (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`), `R-9K9QQ`, `R-0P9G7`, `R-BTB50`
  (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`), `R-HVSQB`
  (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`), `R-6EKEX`, `R-WQRM7`
  (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`), `R-YP71A`
  (`crates/farhelm-supervisor/src/grid/CONTRACT.md`), `R-X6EM7`, `R-66XZH`, `R-906SP`, `R-57NB0`, `R-EPFWC`, `R-MAH6H`,
  `R-F9ZKP`, `R-AY60M`, `crates/terminal-host/SPEC.md`: Tab-open gate conditions stay unchanged; an unreadable host is
  never treated as gone and never gets Restart advice; unsafe folders keep their repair text and incomplete launch
  listings keep their checking message; attach refusal wording stays unchanged; a New terminal start that didn't finish
  is never worded as a clean refusal when something may remain, and unconfirmed cleanup still names what may remain;
  terminal-host wire/format surfaces do not change.
- `R-JARWN` (`crates/farhelm-proto/CONTRACT.md`), `R-W8BNX` (`crates/farhelm-proto/src/gui_api/CONTRACT.md`): The helper
  shared with `host_attach_refusal` keeps taking the attach reason and `lasting_refusal` from one observation, with the
  same value in every case; `open_tab` refusals never set the flag.
- `R-48MNQ`, `R-RSRBF`, `R-WHJ9X`, `R-S4T8H`, `R-ZW3YM` (`CONTRACT/session-view.md`), `R-0STE1`, `R-0HQSX`
  (`CONTRACT/direct-agents.md`), `R-48NJ4`, `R-F20D9`, `R-MVNCQ`, `R-CZFGC`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-1S9PD`, `R-7Q1B1`
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Automatic recovery shows only its card (never beside the
  neutral `"Reconnecting…"` band); `DirectAgentView` stays untouched so its activity line reads `"Connecting…"` during a
  manual reconnect; nothing under the unreachable-host card is reachable (tab-close Dismiss is withheld while inert).
- `R-9AFFA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-Q52B9` (`CONTRACT/direct-agents.md`), `R-XJGTX`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-FYHV7` (`CONTRACT/sessions-lifecycle.md`): Chat exit rows
  never change with the session row's annotation, a chat keeps following the shared text size at both limits, and
  session and New terminal waiting lines keep their own lifetime.
- `R-G9KB0` (`CONTRACT/helm-connection.md`), `R-S0XCJ`, `R-KE5VJ`, `R-1AA63`, `R-R6TZG` (`CONTRACT/keyboard-focus.md`),
  `R-N9C6S`, `R-V21EK`, `R-7KPFS`, `R-BHA03`, `R-NJES0` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-W9SPS`
  (`CONTRACT/notifications-notices.md`): Tab-close Dismiss acts only on the presented frame's unchanged failure/waiting
  record, returns focus home when focused, and leaves late bell reports unchanged; the neutral `"Reconnecting…"` band
  has status role and an accessible name; host text joins app words only inside a `HostSentence`.
- `R-PGWZB`, `R-EDBS2`, `R-DYVZK`, `R-632BV` (`CONTRACT/attachments.md`), `R-6YTCT`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), `R-V5WP6`, `R-53H0K`, `R-HNHN8`
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Interrupted uploads keep exact sent-vs-unsent publication
  truthfulness and once-only reporting across terminals and direct-agent chats.
- `R-14Z7Z`, `R-SGXW9`, `R-WD0ER` (`CONTRACT/open-url-and-tunnels.md`), `R-G4KWT`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), `R-ESSR9`, `R-SH24Q`, `R-KE4A4`, `R-056D0`
  (`crates/farhelm-helm/src/sessions/CONTRACT.md`), `R-CMWST` (`crates/farhelm-helm/INTERNALS.md`): Desktop-initiated
  tunnel open failures stay in the per-session dismissible notice across switches and refreshes without logging tunnel
  URLs, approval-card post-approval failures still go to `open-url`, and save ordering/cleanup/status stay unchanged.
- `R-48XTJ`, `R-YNDD0`, `R-RJVZX`, `R-WT484`, `R-F64VS`, `R-4DGJ9`, `R-SMCM7` (`INTERNALS.md`): No per-harness or
  per-provider branches outside mapped places; session/tab IDs and socket paths kept in structured `tracing` logs;
  confirmed decisions preserved and refined in `spec-lore/HISTORY.md`; no copyleft code.

### Must change

All edits below are routine feature-level, module-contract, manifest, and history alignments following directly from the
settled findings (none meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer": no security
boundary, fundamental cross-cutting principle, approval-gated rule, or genuine product ambiguity is altered):

1. **`R-E1B0S`** (`crates/gui/farhelm-grid-model/CONTRACT.md`, **PR 1**) — _follows directly from settled behavior
   (`bracketed-file-paths-never-link` and `path-touching-text-never-links`)_:
   - **Current Summary**:
     > Accepted gap: whitespace, quotes, brackets and the marks R-N67K8 lists delimit printed paths, so a file name
     > containing one is never offered whole.
   - **Planned new Summary**:
     > Accepted gap: whitespace, quotes, braces, angle brackets, U+2500–U+259F and the marks R-N67K8 lists delimit
     > printed paths, as do parentheses and square brackets except a balanced pair with path text directly on both sides
     > whose contents are not themselves a path (detail), so a file name containing a delimiter is never offered whole.
   - **Current Detail**:
     > Refines R-0XTTT.
   - **Planned new Detail**:
     > Refines R-0XTTT. A pair stays in the path, with any brackets nested in it, when a name character or `/` stands
     > directly before its opening bracket, a name character, `/` or an extension directly after its closing one, and
     > the pair's contents would not themselves be recognized as a path, as in `app/[id]/page.tsx` and `report(1).pdf`.
     > Any other bracket delimits, so `Update(src/main.rs)`, `open(src/main.rs).read()`, `src/app.ts(12,5): error` and
     > `[name](src/main.rs)` still offer the path alone. At a cut, such a bracket doesn't settle where a path ends
     > (R-NGDBY).
   - Append PR 1's bracket, border, and excerpt tests to `enforced_by`.

2. **`R-1ZDXK`** (`crates/gui/farhelm-grid-model/INTERNALS.md`, **PR 1**) — _follows directly from settled behavior
   (`path-touching-text-never-links` and `path-with-line-range-never-links`; Summary unchanged)_:
   - **Current Detail (second bullet parenthetical)**:
     > (sentence punctuation, a `:line:column` suffix)
   - **Planned new Detail (second bullet parenthetical)**:
     > (sentence punctuation, a diagnostic location suffix, R-N67K8)
   - **Current Detail (final sentence)**:
     > Fewer than three divider glyphs never count, since a file name may start with one or two dashes or underscores.
   - **Planned new Detail (final sentence)**:
     > Fewer than three ASCII divider glyphs never count, since a file name may start with one or two dashes or
     > underscores. A single box-drawing or block glyph already ends the tail (R-E1B0S).

3. **`R-N67K8`** (`CONTRACT/file-links.md`, **PR 1**) — _follows directly from settled behavior
   (`path-with-line-range-never-links` and `path-touching-text-never-links`)_:
   - **Current Summary**:
     > Diagnostic line/column suffixes and trailing punctuation are excluded from paths; printed paths and web addresses
     > end at ideographic and full-width stops, commas and closing brackets (detail); relative paths resolve against the
     > session's directory, not the shell's later one.
   - **Planned new Summary**:
     > Diagnostic line/column suffixes (including line ranges and `#L` anchors) and trailing punctuation are excluded
     > from paths; an absolute, `~/`, `./` or `../` path after `=` in an option or assignment starts after the `=`
     > (detail); printed paths and web addresses end at U+2500–U+259F table borders and ideographic and full-width
     > stops, commas and closing brackets (detail); relative paths resolve against the session's directory, not the
     > shell's later one.
   - **Planned new Detail** (added as a paragraph after the one listing the marks):
     > The suffixes are `:line` and `:line:col`, their ranges (`:12-58`, `:12:4-20`, `:12:4-15:8`) and `#L` anchors
     > (`#L12`, `#L12-L20`, `#L12-20`). A path starts after the first `=` when no `/` comes before it and `/`, `~/`,
     > `./` or `../` follows, as in `--out=/srv/a.csv`. Otherwise `=` is part of the name, as in `dir/a=b.txt`. What
     > follows the `=` must still count as a path (R-57YR9).
   - Append PR 1's range, border, and `=` tests to `enforced_by`.

4. **`R-1TGWM`** (`CONTRACT/file-links.md`, **PR 1**) — _follows directly from settled behavior
   (`path-with-line-range-never-links`)_:
   - **Current Detail** (first bullet):
     > the head row ends in an unclosed path-like token with no trailing sentence or label punctuation or `:line`
     > location (padding after it is ignored);
   - **Planned new Detail** (first bullet; Summary unchanged):
     > the head row ends in an unclosed path-like token with no trailing sentence or label punctuation or diagnostic
     > location suffix (R-N67K8; padding after it is ignored);
   - Append PR 1's cut-path location-suffix test to `enforced_by`.

5. **`R-GC548`** (`CONTRACT/terminal-core.md`, **PR 2**) — _follows directly from settled behavior
   (`cursor-invisible-on-light-background`) while preserving the 2026-11-21 theme-only cursor rule_:
   - **Current Summary**:
     > The cursor keeps the theme's color even when a program sets its own.
   - **Planned new Summary**:
     > The cursor uses the theme's cursor colors even when a program sets its own, switching to the theme's dark cursor
     > accent over light cell backgrounds for contrast.
   - **Current Detail**:
     > The cursor is drawn in the theme's color even when a program sets its own cursor color.
   - **Planned new Detail**:
     > The cursor is drawn in the theme's two cursor colors even when a program sets its own cursor color. Over a dark
     > cell the light color draws the cursor and the dark one draws the character under a block cursor. Over a light
     > cell the two swap.
   - Add PR 2's cursor-contrast tests to `enforced_by`.

6. **`spec-lore/HISTORY.md` (`R-GC548` entry, PR 2)** — _follows directly from settled behavior (`R-4DGJ9`, `R-SMCM7`)_:
   - **Current text**: No entry for this change.
   - **Planned new entry** (dated when written):
     > (R-GC548) The cursor still ignores a color the program sets. Over a light cell it now swaps the theme's own two
     > cursor colors so it stays visible, which refines the 2026-11-21 decision. Source: plan
     > `terminal-links-and-chrome-polish`.

7. **`R-1G35Z`** (`CONTRACT/terminal-core.md`, **PR 2**) — _follows directly from settled behavior
   (`text-size-buttons-hide-limit`)_:
   - **Current Summary** (second sentence):
     > All open terminals change text size together within a fixed range.
   - **Planned new Summary** (second sentence):
     > All open terminals change text size together within a fixed range, and at either end that end's button is
     > unavailable and says why.
   - **Planned new Detail**: Append
     `"At either end of the range, that end's button is unavailable and explains that the limit has been reached."` and
     update `enforced_by` with PR 2's header tests.

8. **`R-X2Z4P`** (`CONTRACT/terminal-core.md`, **PR 3**, building on `terminal-input-and-scroll.md`'s edit) — _follows
   directly from settled behavior (`reconnect-press-shows-no-progress`)_:
   - **Current Summary** (after `terminal-input-and-scroll.md` lands):
     > The recovery phase shows in the terminal with a way to retry at once during scheduled waits (shown unavailable
     > while an attempt is under way). A recovered terminal reattaches like any attach, landing where the session is now
     > or, if it was scrolled back, at the reading place R-NEW keeps.
   - **Planned new Summary**: Keep `terminal-input-and-scroll.md`'s text and append:
     > After the user presses Reconnect on a stopped terminal that still shows a screen, a neutral `Reconnecting…` line
     > shows over it until the terminal is live, stops again or the reconnect card takes over.
   - **Planned new Detail**: Append:
     > The line has no button. Once a screen has been shown, it covers every stop that offers Reconnect: a stall
     > (R-QT6HH), another detach, a refused attach and repeated unreadable messages (R-13JEK). With no screen yet, as
     > after a shell tab's first attach is refused (R-2VD3M), the ordinary connecting message shows instead.
   - Append PR 3's manual-reconnect progress tests to `enforced_by`. (`R-QT6HH` and `R-13JEK` remain unchanged.)

9. **`R-DQE5Y`** (`CONTRACT/terminal-core.md`, **PR 3**) — _follows directly from settled behavior
   (`signal-exit-line-unexplained`)_:
   - **Current Summary** (clause):
     > how the program ended shows below the last row;
   - **Planned new Summary** (clause):
     > how the program ended, including a user's stop, shows below the last row;
   - **Planned new Detail**: Append:
     > On the agent's terminal, a stop annotation (R-ZKTPS) joins a known exit code and replaces a bare signal.
     > Otherwise common portable signals are named in words with their number (on both the terminal's exit line and a
     > chat's exit entries), and other signals show the number alone.
   - Append PR 3's signal and stop-annotation exit-line tests to `enforced_by`.

10. **`R-ZKTPS`** (`CONTRACT/session-status-row.md`, **PR 3**, building on `supervisor-session-and-checkout-copy.md`'s
    edit) and **manifest pins** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, **PR 3**) — _follows directly from
    settled behavior (`signal-exit-line-unexplained`)_:
    - **Current `R-ZKTPS` Summary** (after `supervisor-session-and-checkout-copy.md` lands):
      > A user stop yields Exited with an annotation, not a stopped status: "stopped before it finished starting" or
      > "stopped by user". Older rows can carry an earlier wording, which still counts as a stop (detail).
    - **Planned new `R-ZKTPS` Summary**: Keep `supervisor-session-and-checkout-copy.md`'s text and append:
      > The main terminal's exit line names that stop alongside a known exit code or in place of a bare signal.
    - Append PR 3's terminal stop-annotation tests (including the legacy annotation) to `R-ZKTPS`'s `enforced_by`.
    - **Manifest fix (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`)**: Add `"R-ZKTPS"` and `"R-RSKP3"` to
      `implements_rules` so `terminal/attached.rs`'s use of the stop annotations and exit codes routes cleanly.

11. **`R-W9PAV`** (`CONTRACT/terminal-tabs.md`, **PR 3**) — _follows directly from settled behavior
    (`failed-tab-close-names-internal-id`)_:
    - **Current Summary** (sentence on reply-bound line):
      > At the 20-second reply bound show a neutral line under the strip and no window notice.
    - **Planned new Summary**: Insert immediately after that sentence:
      > The user can dismiss a refusal or waiting line under the strip.
    - **Current Detail**:
      > The line goes when the tab does, when the close's late notice arrives, on the tab's next close, or on a window
      > reset.
    - **Planned new Detail**:
      > The line goes when the tab does, when the close's late notice arrives, on the tab's next close, when the user
      > dismisses it, or on a window reset. Dismissing a refusal also drops its pending window notice. Dismissing a
      > waiting line changes nothing about the close or its late report in the bell.
    - Append PR 3's tab-close Dismiss tests to `enforced_by`.

12. **`R-0AM7N`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, **PR 3**, building on
    `session-errors-and-retry.md`'s edit) — _follows directly from settled behavior
    (`failed-tab-close-names-internal-id`)_:
    - **Current Summary** (after `session-errors-and-retry.md` lands):
      > ...or when the user dismisses a session's line (missing rows, removals and accepted gaps in detail).
    - **Planned new Summary**:
      > ...or when the user dismisses the line (missing rows, removals and accepted gaps in detail).
    - **Current Detail**:
      > The line also goes when the tab leaves the row's tab list or on the next close of that tab.
    - **Planned new Detail**:
      > The line also goes when the tab leaves the row's tab list, when the user dismisses it, or on the next close of
      > that tab.
    - Append PR 3's waiting-line Dismiss test to `enforced_by`.

13. **`R-6V6DF`** (`CONTRACT/keyboard-focus.md`, **PR 3**, building on `session-errors-and-retry.md`'s edit) — _follows
    directly from settled behavior (`failed-tab-close-names-internal-id`)_:
    - **Current Summary** (after `session-errors-and-retry.md` lands): closed list containing
      `a session's outcome line that it dismissed (R-FYHV7)`.
    - **Planned new Summary** (written as an insertion so `dictation-pill-feedback.md` merges cleanly): insert directly
      after `(R-FYHV7)`:
      > , a tab close's refusal or waiting line that it dismissed (R-W9PAV)
    - **Planned new Detail**: Add after `session-errors-and-retry.md`'s paragraph on session outcome lines:
      > The same holds for a tab close's line, whether another line, a terminal, a chat or the recovery card moves into
      > its place.
    - Append PR 3's double-click Dismiss tests (another line, terminal, chat, and recovery card) to `enforced_by`.

14. **`spec-lore/HISTORY.md` (`R-W9PAV`, `R-6V6DF` entry, PR 3)** — _follows directly from settled behavior (`R-4DGJ9`,
    `R-SMCM7`)_:
    - **Current text**: No entry for this change.
    - **Planned new entry** (dated when written):
      > (R-W9PAV, R-6V6DF) The user can dismiss a tab close's refusal or waiting line and double-click protection
      > extends to it. Dismissing a refusal drops its pending window notice, in keeping with the 2026-12-24 entry, so
      > that a refusal the user has read does not come back; dismissing a waiting line leaves late bell reports
      > unchanged. Source: plan `terminal-links-and-chrome-polish`.

15. **`R-NY7J3`** (`CONTRACT/file-links.md`, **PR 4**) — _follows directly from settled behavior
    (`download-failure-names-no-file`)_:
    - **Current Summary** (first sentence):
      > Copy status reads "Copying…", then "Copied to clipboard" (fades) or "Copy failed:" with a reason (stays until
      > next click).
    - **Planned new Summary** (first sentence):
      > Copy status reads "Copying…", then "Copied to clipboard" (fades) or "Copy failed:" with a reason and the file
      > name (stays until next click).
    - **Current Detail** (clause):
      > or "Copy failed:" with the reason, which stays until the next click.
    - **Planned new Detail** (clause):
      > or "Copy failed:" with the reason and, on a line of its own, the file's name, which stays until the next click.
    - Append PR 4's terminal and chat copy-failure file-name tests to `enforced_by`.

### Concern checklist

- **Root `INTERNALS.md` concern triggers**:
  - `R-3BX7G` (helm–supervisor wire): No — no wire message types, fields, framing, or protocol versions change; only
    human-readable error strings returned by `open_tab` and `open_from` are clarified.
  - `R-6D400` (terminal and agent host wire): No — `crates/terminal-host/SPEC.md` read; no terminal-host or agent-host
    wire frames, tags, or snapshots change.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No — no database schema, preference, or state-directory format changes.
  - `R-QMPWJ` (running sessions): No — older sessions and terminal hosts replay unchanged.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts")**:
  1. Older/newer component wire or persisted compatibility: No — wire schemas, protocol versions, and persisted formats
     are unchanged; an older supervisor keeping its old New terminal wording or legacy stop annotation is handled
     cleanly.
  2. Surviving restart or running session after update: No — nothing persisted changes; running sessions continue
     unaffected.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No CLI surface change; one
     `farhelm agent open-url` error text from shared `open_from` changes from `"the helm is shutting down"` to
     `"Farhelm is shutting down"` (opened `CONTRACT/open-url-and-tunnels.md`, `R-WD0ER` still holds).
  5. Outbound connection, credential flow, trust decision, or destructive action: No — opened `CONTRACT/file-links.md`
     (`R-F53V8`, `R-XH6XQ`, `R-4NRBB`), `CONTRACT/open-url-and-tunnels.md` (`R-NM54E`, `R-14Z7Z`), and
     `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` (`R-NNGTQ`). Recognized file paths still require host
     `stat` and a presented disclosure before any transfer, macOS quarantine marking and failure wording stay intact
     (including on double failure), tunnel open notices carry only a `u16` port so no URL credentials or queries can
     appear, and New terminal Delete advice matches `host_attach_refusal`'s identified-or-adopted guard.
  6. Per-harness or per-provider branch outside mapped places (`R-48XTJ`): No — branches are on `StreamKind` and target
     OS only, never on individual harnesses or providers.
- **Short UI operations** (`.agents/spec-compliance-review.md`, "Short UI operations"): Complies — no new async UI
  operation or dialog overlap is introduced. Disabling text-size buttons at 9/28 prevents no-op clicks, tab-close
  Dismiss is a synchronous local state removal guarded by `ActionFrame::shown_before_press` (`R-G9KB0`) and double-click
  swallowing (`R-6V6DF`), and manual Reconnect is already a non-blocking network reattach whose `"Reconnecting…"` band
  offers no second button so presses cannot overlap.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11 (never
per PR at step 8), using the routing commands above (or `scripts/spec-for --diff <base>..<head>`), and follow
`.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up fixes. Any rule change not listed under
`### Must change` that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block
(`plans/.agents/executing.md`, "Executing one plan", step 10). Verified local text and spec corrections do not restart
ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
