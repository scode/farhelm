# Links and paths in the terminal open whole

A web address or file path printed in a terminal is recognized from its real start to its real end, so a click opens
what the program printed. A click also does one thing only: it opens a link once, types nothing into the program, and
doesn't act on text hidden under a message.

## Goal

- A web address or path followed directly by an ideographic or full-width stop, comma or closing bracket ends before
  that mark, in terminals and in the Farhelm interface's transcript.
- An address with parentheses, such as one ending in `Rust_(programming_language)`, opens whole. A closing parenthesis,
  quote, `!` or `*` that belongs to the surrounding text is not part of it.
- An address in Markdown bold opens without the asterisks, and a bold localhost address with a port can be clicked.
- An address of 3,000 characters, wrapped over many rows, opens whole from any of its rows. One too long to be read
  whole is no link; it never opens cut short.
- The path in `src/a.c:12:5: error`, `main.c:12:` and `Modified src/main.rs:` can be hovered and downloaded.
- When two long paths are listed on two lines, each can be hovered and downloaded. A path that a program broke over two
  lines still works from both.
- A double-click on a link in a terminal opens it once, also when the program handles the mouse.
- An Option-click (Alt-click) that opens a link sends the program no arrow keys. Elsewhere it still moves the cursor.
- A click on the message at the top of a terminal or chat puts the message away and does nothing to the text under it.
  The wheel still scrolls there.
- After scrollback was cleared, a selection stays on its lines when new output scrolls the screen for the first time.
- After a drag that the program handled, the hint about selecting text appears even if the copy key was pressed at once.

## Outcomes

- `cjk-punctuation-joins-printed-links.md` (`fix spec+code`): end links at the ideographic and full-width stops, commas
  and closing brackets, for web addresses and paths. The rule (R-N67K8) states the behavior. PR 1.
- `parenthesis-cuts-printed-address.md` (`fix code`): allow these characters inside an address, and drop an unbalanced
  closing parenthesis or a trailing quote, `!` or `*` from its end. The entry says that it can share one change with the
  next one, so the two share a PR although this one is over about 40 lines. PR 2.
- `bold-markdown-address-keeps-asterisk.md` (`fix code`): an address doesn't end in an asterisk, with tests for the
  three examples (`**https://example.test/a**`, `**https://example.test**`, `**http://localhost:5173**`). PR 2.
- `long-wrapped-address-opens-cut-short.md` (`fix code`): read the whole wrapped line up to the limit that already
  applies to file paths, so that long addresses work, or at the least offer no link when the address is cut at the
  limit. PR 3.
- `trailing-colon-blocks-file-link.md` (`fix code`): strip one colon that follows a line or line:column suffix before
  stripping the suffix, in both places that judge the token. The broader shape also strips a bare label colon and
  updates the test that pins it. PR 4.
- `two-long-paths-joined-as-one.md` (`fix spec+code`): offer the two separate paths again when the host doesn't find the
  joined file, or refuse to join when the lower row is a path in its own right. The rules (R-1TGWM, R-1ZDXK) state the
  behavior. PR 5.
- `double-click-opens-link-twice.md` (`fix code`): record a link press only for the first click of a series, with a
  test. PR 6.
- `option-click-link-sends-arrow-keys.md` (`fix code`): skip the cursor move when a link press is pending, or don't open
  the link while Option is held. PR 6.
- `copy-key-suppresses-drag-notice.md` (`fix spec+code`): take the mark when the waiting time ends instead of at the
  release, and say so in the rule (R-5QGED). PR 6.
- `top-message-click-acts-underneath.md` (`fix code`): the message takes the click and dismisses itself, while the wheel
  still scrolls the terminal. The entry asks to do it together with a neighboring finding about the attachment messages,
  which another plan holds; see `## Dependencies`. PR 7.
- `cleared-scrollback-moves-selection.md` (`fix code`): after a reset, and on attach with no scrollback, the host sends
  an empty scrollback message that carries the next line's number, or the app drops the selection when the numbering
  first becomes known. PR 8.

None of these entries states a size gate; their line counts are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer, on 2026-12-24:

- The terminal's keys, links, scrolling and text are made right in the cases programs really use. This covers every
  finding here except the four below.
- Stray input is ignored, following the council's opinion: `double-click-opens-link-twice.md`,
  `option-click-link-sends-arrow-keys.md` and `top-message-click-acts-underneath.md`.
- An action that is dropped or refused always says so: `copy-key-suppresses-drag-notice.md`.

By the planner:

- Two long paths: fall back when the host finds no file it can read at the joined path, rather than refuse to join.
  Refusing is simpler, but the outcome itself says that it breaks real cuts in the middle of a folder path, and an
  existing test pins those.
- Long addresses: read up to the limit for paths, and offer no link beyond it. Reading still stops at a row with a
  blank. Every row that is read counts as part of the link, so reading a whole paragraph would cancel a hover or a press
  whenever later text of it arrives.
- Trailing colon: the broader shape. `Modified src/main.rs:` is common, and R-N67K8 already excludes trailing
  punctuation.
- The ideographic marks separate paths, not only end them, because Chinese and Japanese text has no space after them.
  The cost is that a file name or an unescaped address containing such a mark is cut there; the rules say so.
- Option-click: the cursor move is skipped only when the click can open something. A path-looking word that names no
  downloadable file keeps the cursor move, since otherwise Option-click would do nothing there.
- Top message: a click also puts away "Downloading…" or "Copying…". The transfer goes on and its outcome is still shown.
- Cleared scrollback: the host sends the number. Dropping the selection in the app would lose what the user selected.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-1TGWM,
  R-MMYJW, R-M5XPE, R-DVRZ1, R-5QGED.

## Implementation outline

### PR 1: ideographic and full-width marks

One string constant in `crates/gui/farhelm-grid-model/src/links.rs`, beside `JS_SPACE`, holds the marks. `URLS` inserts
it into its character classes, and the path code asks whether it contains a character, so there is one list:

- stops: U+3002, U+FF0E, U+FF61
- commas: U+3001, U+FF0C, U+FF64
- closing brackets: U+3009, U+300B, U+300D, U+300F, U+3011, U+3015, U+3017, U+3019, U+301B, U+FF09, U+FF3D, U+FF5D,
  U+FF60, U+FF63

`URLS` excludes them from both classes. In `paths.rs`, `path_tokens` splits its chunks at them as it does at whitespace,
and `separates` includes them, so a cut path's continuation ends there too. Splitting the chunks also lets a path after
`https://a.test/x，` be found, because the refusal of chunks containing `://` then stops at the mark. It also means that
text after a refused scheme and a mark can be offered, as `document.domain` in `javascript:alert。document.domain`. The
host's check still decides about it. Test that case on purpose. The comments in `paths.rs` that call a token
whitespace-delimited are updated.

Not built: opening brackets, and the full-width `！`, `？`, `：` and `；`, which the outcome doesn't name.

Tests, in the tables of `tests/links.rs` and `tests/paths.rs`: each mark directly after an address and after a path,
with text after it, on the grid and through `text_links`; the link's cell range ends before the wide mark; a path cut
over two rows whose continuation is followed by a mark. Rules: R-N67K8, R-D3RVW, R-E1B0S, R-1ZDXK, R-NGDBY.

### PR 2: parentheses and emphasis

`URLS` today allows none of `'`, `!`, `*`, `(` and `)` in the middle of an address. Allow them, but only after the site
name, that is after the first `/`, `?` or `#`. The pattern then matches greedily, and one new helper in `links.rs` finds
where the address really ends. `row_links` and `text_web_ranges` both call it, before `host_prefixed`:

1. If a `'` or `*` stands directly before the address, end it at the next one of the same kind.
2. End it at the first `)` that closes no `(` within the address.
3. Drop trailing characters that the pattern's last class excludes today, and `*`, but keep a `)` that is balanced.

The search goes on from where the address ended, not from where the pattern stopped. So
`[a](https://a.test/x)(https://b.test/y)` and `['https://a.test/x','https://b.test/y']` still give two links each.

If the pattern can accept balanced groups itself and the code gets shorter, that is as good; the results above decide.
The helper must not make an address longer than it is today except by the five characters above and what follows them.
`tests/fixtures/links-oracle.json` replays recorded behavior: where it disagrees because of this fix, add the case to
`links-oracle-exceptions.json` with the reason, as that file does for others.

Not built: other Markdown decoration (`_`, `~~`), or any change to how a hyperlink's text is judged (R-38NZE).

Tests, on the grid and through `text_links`: the Wikipedia address alone, inside `(...)`, and followed by `.` and `),`;
the three bold examples; an address in single quotes followed by more text without a space; the two examples above;
`([Rust](https://a.test/Rust_(p)),[C](https://c.test/))` gives both addresses; `https://example.test/x)` still ends
before the parenthesis. Rules: R-D3RVW, R-NGDBY, R-458GX.

### PR 3: long wrapped addresses

`url_window` in `links.rs` stops 2,048 units away in either direction, and `row_links` matches the clipped text. Keep
the two counts, one per direction, and raise them to the limits of `paths.rs`: `MAX_TEXT_UNITS` (8,192) and
`MAX_WRAP_ROWS` (128). When a direction stops at a limit, and not at a blank or the end of the wrap, return `None`, and
`row_links` offers no printed link. Also drop a match that is itself over either limit; from a row in its middle, both
directions can end within theirs.

So an address within the limits is never cut short, and one over them opens from none of its rows. One corner remains: a
row that holds the end of a short address and the start of one over the limit offers neither. The short one still opens
from its other rows. Accept it.

Keep the stop at a row containing a blank, and keep counting an empty row as one unit. Update the comments that name
2,048, one in `direct_agent/tests.rs` included. `selection.rs` has its own 2,048 for word selection; leave it.

Cost: the read runs for a hover and for each redraw under it, over at most twice what path recognition already reads.

Tests: a 3,000-character address opens whole from its first, a middle and its last row, and contains another `https://`
near its end; two 5,000-character addresses on one line, separated by a blank, each open from every row, the shared one
included; an address one unit or one row over a limit gives no link from its first, a middle and its last row, and one
exactly at the limit does; an address over the limit and a short one in the same row, where neither direction passes the
limit, give only the short one; a short address in a wrapped paragraph longer than the limit still links. Rules:
R-1A6GH, R-D1QPV, R-WESKB, R-MAM83.

### PR 4: a colon after a path

In `paths.rs`, one small helper drops trailing marks, then one colon, then the location (`without_location`).
`path_tokens` uses it in both places: for the whole chunk, before `SCHEME` is asked, and for each piece. A real scheme
keeps its colon inside the token, so `javascript:alert:` and `mailto:a@b.test:` are still refused.

`cut_path_link` checks separately for a head that ends in a colon. The head's path now ends before the colon, which the
check `last_end != end` already refuses, so remove the separate one.

Tests: `src/a.c:12:5:`, `src/a.c:12:`, `main.c:12:5:`, `Modified src/main.rs:` and `(src/a.c:12:5:)`; the scheme cases
of `paths_exclude_diagnostic_locations_prose_punctuation_urls_and_versions`, each with a colon added.
`a_head_ending_in_punctuation_or_a_label_never_joins_the_path_below` now expects `video/mp4` instead of `video/mp4:` and
must still not join. Rules: R-N67K8, R-2F1VQ, R-1TGWM.

### PR 5: two long paths, one per line

- `paths.rs`: a public `row_path_link_at(position)`, which is `path_link_at` without the cuts, over `soft_path_links`.
- `terminal/files.rs`: `Check` gets a variant for "no file there", undisclosed like `NotActionable`. `from_stat` uses it
  for `NotFound` and `NotReadable`. `answered` notifies on it, and `FileLinks::missing(link)` tells the owner, beside
  `ready_for`. An error, a folder and every other status stay `NotActionable`.
- `NotReadable` has to count, with the reason in a comment (R-R73TB): when `/x/a.txt` exists and `/y/b.txt` is listed
  under it, the joined `/x/a.txt/y/b.txt` fails with "not a directory", which `io_status` in
  `crates/farhelm-supervisor/src/service/downloads.rs` reports as `NotReadable`. Don't change `io_status`; hosts with an
  older supervisor would keep the bug.
- `terminal/attached.rs`: `render` already hands the view the file check's readiness each frame. In the same place,
  before that, it tells the view when the hovered link is missing.
- `terminal.rs`: the view then remembers that link, if `row_path_link_at` gives something else at that cell. `link_at`
  answers with `row_path_link_at` wherever the model's own answer equals the remembered link. Hover and release both go
  through `link_at`, so they agree.
- The hovered link changes, so `follow_files`, later in the same `render`, checks the row's own path like any new hover.
  Nothing is underlined or clickable before its answer.
- `refresh_hovered_link` forgets the remembered link once the model no longer finds it under the pointer. That covers
  leaving its cells and any change to the text. It is one field for the current hover and no cache (R-JTMKN).

`GridModel` keeps no state about it. Three or more such rows are not joined today and need nothing. The Farhelm
interface's transcript never joins lines, so nothing asks `missing` there. The module docs of `terminal/files.rs` ("One
hover, one check") get a pointer to R-1TGWM.

Not built: a check of both spellings at once, or a memory across hovers. A new hover asks for the joined file first
again, which costs one more round trip.

Tests in `terminal/files/tests.rs`, beside `both_halves_of_a_cut_path_check_and_save_the_whole_file`: the host answers
`NotFound`, and in a second case `NotReadable`, for the joined path, then each row's own path is checked, disclosed and
saved; moving from one row to the other checks the other; after leaving and returning the joined path is asked first; a
failed request doesn't fall back; output that changes the lower row ends it. In `downloads.rs`: `inspect` of a path
below a regular file gives `NotReadable`. Rules: R-1TGWM, R-1ZDXK, R-7V1TS, R-HS80C, R-HDDB6, R-F53V8, R-M5XPE, R-JTMKN,
R-R73TB.

### PR 6: clicks and the copy key

All in `crates/gui/farhelm-gui/src/terminal/attached.rs`.

- Double-click: in `press`, build the `LinkPress` as today, and store it only for the first press of a series
  (`event.click_count` at most 1) or while the link is held back by a refusal (`refusal_waits_for_hover`). A held-back
  link opens nothing, and its second click must refuse again: `press` has just cleared the explanation, and only
  `link_released` brings it back (R-7RPY1, R-FAJVX).
- The rest of `press` must still see the link. `withholds_press` already uses `link`, so the program doesn't get the
  second press. `copy_press` reads `self.link_press`; judge it from the record before that is dropped. For a repeated
  copy chord it must also hold when the file's display hasn't come back yet, so that `file_disclosure` is empty.
  Otherwise the second click selects a word, and copying that cancels the pending copy of the file (R-1JGRX).
- Option-click: `end_selection` runs before `link_released`, and types the arrow keys only for a gesture marked `quick`.
  In `press`, start the gesture as not quick when the record, before it is dropped, is for a web address, or for a file
  with `file_disclosure` or `file_held_back`. That also covers a fourth quick click, which `press` treats like a first.
  With web links set to go to the program only, no record is built and the cursor move stays.
- Copy key: `drag_notice_released` takes the `Mark`; take it in `drag_grace_over` instead and drop the parameter.
  `drag_grace_over` also returns when the terminal's tab is hidden (`self.hidden`); without that, the notice could open
  late when the tab is shown again. A press in the terminal still cancels the notice (`drag_notice_pressed`), and so
  does the terminal becoming inert (`set_inert`). `open_drag_notice` keeps its own refusals: a dialog or menu that holds
  the keyboard, and an open link display.
- Update the module docs ("The grace window") and the matching entry in `docs/gpui/parity/terminal.md`, which list the
  old behavior, and the comments on `ShownNotice::mark` and `open_drag_notice`, which speak of the release.

Not built: a general filter for repeated clicks. The transcript's own clicks belong to other findings. So does the
second click on a file whose display was clipped or covered, which clears the explanation today and still will
(`terminal-second-click-refused-file-silent.md`, queued without an outcome).

Tests in `terminal/attached/tests.rs`: a double- and a triple-click on a web link under mouse reporting open one page
and report nothing to the program; a double copy-click on a file leaves the file's contents on the clipboard, also when
the second press comes before the display is back; a double-click on a hyperlink whose display is clipped, and on a file
link whose display is held back over the pointer, opens nothing and leaves the explanation showing; a double-click on a
ready file saves it once, also when its display is back before the second press; a double-click on a remote session's
localhost link opens it once and shows no explanation; an Option-click on a web link opens it and sends no keys, and on
plain text and on a path without a ready file still sends them; the notice appears after a key press within the waiting
time, and doesn't after a click in the terminal, with a dialog open, or when the terminal's tab is hidden as the time
ends and is shown again later without any input; going to another tab and coming back before the time ends still shows
it; the second click on a program's hyperlink opens nothing and shows no explanation. Rules: R-DVRZ1, R-MMYJW, R-M5XPE,
R-47Y29, R-SZ05K, R-7RPY1, R-FAJVX, R-1JGRX, R-TDWGH, R-FYYPX, R-AKPGS, R-Y6G4A, R-5QGED, R-CVZHA, R-35JH4, R-GF2M4.

`assert_repeat_click_refused` and the tests that use it must stay as they are.

### PR 7: the message at the top

The refused-click line and the file status line are drawn over the text and let the pointer through. Wrap both in one
helper in `terminal/disclosure.rs`: GPUI's `block_mouse_except_scroll`, which the transcript's "new lines" pill already
uses, and a listener for a mouse-down of any button that calls the owner.

- `RefusalLine::draw` wraps only its ordinary line. The raised copy and its invisible placeholder stay as they are
  (R-FQ0R9, R-FV5SS). `RefusalOwner` gets one more function, which clears the owner's explanation. The surfaces' own
  press handlers have those lines today and call it instead.
- `FileLinks` gets `dismissed`: a failure or a finished success goes through `status_left`, and a progress line through
  `clear_status`. `terminal/attached.rs` and `direct_agent/links.rs` wrap what `status_line` returns.
- The listener stops the event and moves no focus, like the notice's Dismiss button. The line keeps its Status role and
  name (R-R6TZG).
- In the terminal, the listener also calls `drag_notice_pressed`: a click on the message is a press in that terminal,
  which ends the drag hint, shown or waiting (R-CVZHA, R-5QGED).

The surface's own `capture_any_mouse_down`, `press` and hover listeners need their area to be hovered, so they don't see
a blocked press. Its scroll listener still does.

When the line appears under a resting pointer, the surface hears that the pointer left. `display_covers_pointer` and the
transcript's `left` could take that for a link display covering its own pointer. The display was closed by the click
that raised the message, so this should not happen. Establish it with a test; it is the one uncertain point here.

A link on the top rows can't be hovered while the ordinary line covers it; a click on the line clears the way.
`hovering_again_after_a_refusal_shows_the_display_and_a_click_opens` uses row 0 and will probably need its link on a
lower row. Keep its assertions.

The doc of `FileLinks::status_line` says that the line takes no pointer; update it. The allowance in the terminal's
`CONTRACT.md` for its summary size names a figure that is already out of date; correct it.

Not built: a change to the tunnel notice, which blocks the pointer already, or to the attachment messages at the bottom.

Tests, for a terminal and for the transcript: a link lies under a failure line and a click on the line opens nothing,
reports nothing to the program, selects nothing, keeps focus and removes the line; the same for a refusal; a click on
"Downloading…" removes it and the outcome still appears; with a copy and a save running, progress is clicked away, one
fails, its failure is clicked away, and the other's progress shows; the wheel over the line scrolls; a link display that
overlaps the line still lets its link be clicked; a click on the line, a right-click too, ends the drag hint, shown and
waiting; a link on the top row can be hovered and opened once the line was clicked away. Rules: R-GJ3JZ, R-9XT34,
R-CVZHA, R-7RPY1, R-2B4KQ, R-FQ0R9, R-14Z7Z.

### PR 8: line numbers after scrollback was cleared

In `crates/farhelm-supervisor/src/service/grid_stream.rs`, both places that send a history batch (`send_history`, used
at an attach, and `cycle`) also send one empty `GridOutput::History` with `first` set to `batch.first`, when the batch
has no lines, `first` is above zero, and the viewer doesn't know the numbering yet. In `send_history` a batch without
lines is always the attach's first or one with a reset, so the answer is always yes; in `cycle` it is
`batch.reset.is_some()`. One helper beside `history_messages` in `grid_output.rs` takes that answer and builds the
messages for both, so no new state is kept. Ordinary cycles without new lines send nothing, as today. Update the docs of
`history_messages`, which say that no lines give no message.

The format allows it: `crates/farhelm-proto/src/grid.rs` says that an empty `rows` is allowed, a fixture pins it, and
the app's `GridModel` sets its numbering from it (`history_anchors_caps_empty_appends_and_reset`). No message, field or
protocol version changes.

A host that still runs the older supervisor doesn't send it, and there the selection moves as today.

Not built: an app-side fallback for such hosts.

Tests in `service/grid_stream/tests.rs`: lines scroll off, `CSI 3 J` erases them, and the reset is followed by an empty
history message with the right number, then the next scrolled line continues from it; the same for an attach after the
erasure; a terminal that never scrolled sends none. One test in the grid model or the terminal view: with those messages
a selection still covers the same text after the first new line. Rules: R-ARNEJ, R-M37BD, R-7MX1P.

## PR stack

| # | Bookmark             | Findings                                   | Size | Rule files edited                                          |
| - | -------------------- | ------------------------------------------ | ---- | ---------------------------------------------------------- |
| 1 | `cjk-marks`          | cjk-punctuation-joins-printed-links        | ~50  | file-links, terminal-links, grid model (both)              |
| 2 | `address-ends`       | parenthesis-cuts-…, bold-markdown-…        | ~70  | grid model CONTRACT                                        |
| 3 | `long-addresses`     | long-wrapped-address-opens-cut-short       | ~55  | grid model CONTRACT                                        |
| 4 | `path-colon`         | trailing-colon-blocks-file-link            | ~35  | file-links                                                 |
| 5 | `two-paths`          | two-long-paths-joined-as-one               | ~90  | file-links, grid model INTERNALS, terminal (both), HISTORY |
| 6 | `one-click-one-act`  | double-click-…, option-click-…, copy-key-… | ~100 | both link parts, layers, terminal INTERNALS, HISTORY       |
| 7 | `top-message`        | top-message-click-acts-underneath          | ~80  | terminal CONTRACT                                          |
| 8 | `scrollback-numbers` | cleared-scrollback-moves-selection         | ~45  | supervisor grid CONTRACT                                   |

The full paths are under `### Must change`.

PRs 1 to 5 build on each other in `links.rs` and `paths.rs`. PR 7 uses the closers of the drag hint that PR 6 describes.
PR 8 stands alone.

## Dependencies

None.

- `files-arrive-whole.md` (queued): its PR 5 makes clicks on the attachment messages at the bottom of a terminal do
  nothing, which `top-message-click-acts-underneath.md` was to be done with. That strip must let a drag through, so it
  uses another mechanism than PR 7. Both change `press` and the conditions for `alt_click` in `attached.rs`; whichever
  lands second keeps both. Its PR 10 adds to R-9XT34, which this plan leaves alone.
- `menus-act-on-what-you-chose.md` (queued) also edits R-DVRZ1, in another clause of the same summary sentence and in
  another sentence of the detail. Whichever lands second keeps both.
- `terminal-scrolls-and-draws` and `keyboards-type-their-letters` (planned at the same time) change scrolling, drawing
  and key input in the same terminal view. They may share text with PRs 6 and 8.
- `direct-transcript-reads-right` changes `direct_agent/links.rs` and what `FileLinks::clicked` returns. PRs 5 and 7
  touch neighboring code.
- `rules-terminal-and-agents` carries the sentence that keeps dropped link findings from being reported again. This plan
  leaves it out.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/terminal-links-open-whole`: after claiming the plan, find its directory with
`cargo xtask records path plan/terminal-links-open-whole`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/terminal-links-open-whole/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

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
`farhelm-plan-terminal-links-open-whole-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-NGDBY, R-2F1VQ, R-57YR9, R-7RD79, R-H06PD: links are recognized conservatively and in order; schemes are no paths; a
  program's hyperlink keeps its cells.
- R-458GX, R-MMYJW, R-47Y29: a printed address still opens only through `web_target`, and loopback links keep their own
  handling.
- R-V6974, R-Z9B69: hidden text still ends a printed address.
- R-Z6HX9, R-NFHM0: transcripts recognize the same addresses and paths, only as a whole, and a new press takes an
  explanation down.
- R-MAM83, R-WESKB, R-D1QPV: a wrapped link resolves whole, a link includes the text around it that could change it, and
  a click uses what was drawn.
- R-HDDB6, R-F53V8, R-HS80C, R-M5XPE, R-PZMVY, R-JTMKN: every file hover checks afresh and silently, a click needs the
  shown disclosure, and nothing is cached between hovers.
- R-7RPY1, R-FAJVX, R-5V0FF, R-8CCXS, R-E8249, R-SZ05K, R-99F5K: a click on a link whose display isn't fully shown is
  refused with an explanation, also a repeated click on a link that is held back.
- R-2VP7A, R-38NZE: what is underlined is what opens, and the judging of a hyperlink's text doesn't change.
- R-R73TB: the code says why the host's status is read as it is.
- R-TDWGH, R-FYYPX, R-AKPGS, R-Y6G4A, R-VSRPH, R-8W33D: withheld presses stay withheld, a drag opens nothing, and the
  web link choice is followed.
- R-1JGRX, R-TASG4, R-D132T: a selection still copies, and a later copy cancels a pending one.
- R-8E0C9, R-V4P1S: unchanged for everything except the drag hint, whose exception the outcome asks for.
- R-CVZHA, R-XZJZF, R-GF2M4: the drag hint keeps its place, its time and its closers, and takes no focus.
- R-9XT34, R-NY7J3, R-14Z7Z, R-R6TZG: a failure stays until the next click or download, and the lines stay announced.
- R-FV5SS, R-FQ0R9, R-2B4KQ, R-PKRA3: a raised explanation takes no input and never hides a link display.
- R-0XTTT, R-9DENH, R-017WP, R-0E2HJ, R-EAST9, R-RN9SB: what counts as a path or address, and the length limits of a
  tunnel offer, stay.
- R-PEJ30, R-FAC96, R-Y1J1E, R-N7S0F, R-XRKHP, R-3RJ9Q, R-6NG78, R-MCW64, R-XH6XQ, R-TYWK4, R-6D2GZ, R-JZJ55, R-TN67E,
  R-VRBXS: the row's own path gets the same check, disclosure and transfer as any other file, and needs its own click.
- R-VW7J4, R-EF4P7, R-6VHWT, R-Q76YA, R-1AA63, R-QTNR6, R-G5V54, R-NJES0, R-PW8TS: selection, voice keys, focus, what
  covers a display, and the wheel stay.
- R-8P5PE, R-62WE3, R-HECB1, R-JS9B1, R-5V0X2: the history stream's versioning and older hosts.
- R-765KA: each exception this plan makes is named in the rule that makes it.
- R-M37BD, R-7MX1P, R-AT0XX, R-6F2BJ, R-1Q9ZE, R-N3K87, R-TZ3PE, R-VMZVR, R-DRV2Q, R-29ZYE, R-BHMV9, R-GHG95: the attach
  order, the settling of resets and the message format stay.

### Must change

- **R-N67K8**, `CONTRACT/file-links.md`, PRs 1 and 4. Follows from `cjk-punctuation-joins-printed-links.md` ("The rule
  states the behavior") and `trailing-colon-blocks-file-link.md`. PR 4 adds the paragraph about the colon, PR 1 the
  rest.
  - Current summary:
    > Diagnostic line/column suffixes and trailing punctuation are excluded from paths; relative paths resolve against
    > the session's directory, not the shell's later one.
  - Proposed summary:
    > Diagnostic line/column suffixes and trailing punctuation are excluded from paths; printed paths and web addresses
    > end at ideographic and full-width stops, commas and closing brackets (detail); relative paths resolve against the
    > session's directory, not the shell's later one.
  - Current detail: only its tests.
  - Proposed detail:
    > The marks are the stops `。` `．` `｡`, the commas `、` `，` `､`, and the closing brackets `〉` `》` `」` `』` `】`
    > `〕` `〗`
    > `〙` `〛` `）` `］` `｝` `｠` `｣`. Chinese and Japanese text puts no space after them, so they end a link even
    > when more text follows. A file name or an unescaped address that contains one is cut there.
    >
    > One colon after a path, or after its line/column suffix, counts as trailing punctuation, as in
    > `src/a.c:12:5: error`.
- **Introductions** of `CONTRACT/file-links.md` and `CONTRACT/terminal-links.md`, PR 1, because R-N67K8 now also speaks
  of web addresses.
  - file-links, current: "Program hyperlinks and web addresses are in the terminal-links part." Proposed: "Program
    hyperlinks and web addresses are in the terminal-links part, except that R-N67K8 lists the ideographic and
    full-width marks that end a printed path or web address."
  - terminal-links, current: "File links are the file-links part;" Proposed: "File links are the file-links part (its
    R-N67K8 also lists the marks that end a printed web address);"
- **R-E1B0S**, `crates/gui/farhelm-grid-model/CONTRACT.md`, PR 1. Follows from the same outcome.
  - Current summary:
    > Accepted gap: whitespace, quotes and brackets delimit printed paths, so a file name with spaces is never offered.
  - Proposed summary:
    > Accepted gap: whitespace, quotes, brackets and the marks R-N67K8 lists delimit printed paths, so a file name
    > containing one is never offered whole.
- **R-D3RVW**, `crates/gui/farhelm-grid-model/CONTRACT.md`, PRs 1 and 2. Follows from the outcomes of both PRs. The
  heading "Table borders end printed URLs" becomes "What ends a printed URL". PR 1 changes the heading and adds "and the
  marks R-N67K8 lists". PR 2 adds the rest.
  - Current summary:
    > U+2500–U+259F delimit printed URLs on the grid and in `text_links`.
  - Proposed summary:
    > U+2500–U+259F and the marks R-N67K8 lists delimit printed URLs on the grid and in `text_links`; punctuation and
    > `*` emphasis around a URL are not part of it (detail).
  - Current detail:
    > Box Drawing and Block Elements often frame table cells. A border against a host name can make the URL unparseable.
    > Against a path it can silently include the next column.
  - Proposed detail:
    > Box Drawing and Block Elements often frame table cells. A border against a host name can make the URL unparseable.
    > Against a path it can silently include the next column.
    >
    > `'`, `!`, `*`, `(` and `)` may stand inside a URL after its host. The URL ends before the first `)` that closes no
    > `(` in the URL, and before the next `'` or `*` when the same character stands directly before the URL. Trailing
    > punctuation, quotes, `!` and `*` are dropped; a balanced `)` stays.
- **R-1A6GH**, `crates/gui/farhelm-grid-model/CONTRACT.md`, PR 3. Follows from
  `long-wrapped-address-opens-cut-short.md`.
  - Current summary:
    > A logical line over 8192 UTF-16 units, or reaching more than 128 rows past its first, is not linkified.
  - Proposed summary:
    > A logical line over 8192 UTF-16 units, or reaching more than 128 rows past its first, is not linkified; for
    > printed web addresses on the grid the bounds apply to the rows read around them (detail).
  - Current detail:
    > The unit bound is `MAX_TEXT_UNITS` in `src/paths.rs`.
  - Proposed detail:
    > The unit bound is `MAX_TEXT_UNITS` in `src/paths.rs`. For printed web addresses on the grid, both bounds apply to
    > the wrapped rows read above the asked row and to those below it, each ending at a row containing a blank, and to
    > the address itself. Where the rows read pass a bound, the row offers no printed address. An address that itself
    > passes one is not offered. The bounds never cut an address short.
- **R-1TGWM**, `CONTRACT/file-links.md`, PR 5. Follows from `two-long-paths-joined-as-one.md`, whose Decision names the
  rule. The maintainer approved its present wording on 2026-12-12, so the change gets an entry in
  `spec-lore/HISTORY.md`, dated 2026-12-24, with the outcome as its source.
  - Current summary:
    > A path cut by a program's line break links to the joined path from either half under strict conditions, for one
    > isolated row pair only (conditions in detail).
  - Proposed summary:
    > A path cut by a program's line break links to the joined path from either half under strict conditions, for one
    > isolated row pair only (conditions in detail); if the host can't find or read such a file, each row's own path is
    > offered instead.
  - Current detail:
    > A deliberate exception to conservative recognition. A path cut by a program's line break links to the joined path
    > from either half when all of these hold:
    >
    > - the head row ends in an unclosed path-like token with no trailing sentence or label punctuation or `:line`
    >   location (padding after it is ignored);
    > - the next row starts with its continuation (indentation is ignored), which does not begin a new `~/` path root, a
    >   repeated decorative divider line, or `,`, `;`, `!`, `?` or `:`;
    > - that continuation would not fit in the head row's remaining columns after allowing up to four columns for a
    >   TUI's right margin;
    > - both the head's final token and the joined token meet the ordinary path rules, so a plain word cannot donate a
    >   head.
    >
    > The exception covers one isolated pair of rows, not chains of hard breaks; soft-wrapped rows never take part.
    > Ordinary terminal wraps still join as before.
  - Proposed detail:
    > A deliberate exception to conservative recognition. A path cut by a program's line break links to the joined path
    > from either half when all of these hold:
    >
    > - the head row ends in an unclosed path-like token with no trailing sentence or label punctuation or `:line`
    >   location (padding after it is ignored);
    > - the next row starts with its continuation (indentation is ignored), which does not begin a new `~/` path root, a
    >   repeated decorative divider line, or `,`, `;`, `!`, `?` or `:`;
    > - that continuation would not fit in the head row's remaining columns after allowing up to four columns for a
    >   TUI's right margin;
    > - both the head's final token and the joined token meet the ordinary path rules, so a plain word cannot donate a
    >   head.
    >
    > The exception covers one isolated pair of rows, not chains of hard breaks; soft-wrapped rows never take part.
    > Ordinary terminal wraps still join as before.
    >
    > Two complete paths printed one per line can meet all of these conditions. So when the host reports that the joined
    > path doesn't exist or can't be read (which is what it reports when the first row's path is a file, not a folder),
    > each row's own path is offered and checked instead, for as long as the pointer stays on the joined path's cells
    > and its text is unchanged. A later hover asks for the joined path first again. A check that gets no answer from
    > the host, or any other answer, changes nothing.
- **R-1ZDXK**, `crates/gui/farhelm-grid-model/INTERNALS.md`, PRs 1 and 5. Follows from the outcomes of both PRs. The
  summary stays. PR 1 changes the second bullet. PR 5 adds the last two sentences of the paragraph after the list.
  - Current detail:
    > A deliberate exception reconstructs one isolated pair of rows broken by a program rather than the terminal. All of
    > these must hold:
    >
    > - neither row is part of a soft wrap: the head neither continues the row above nor wraps, the tail does not wrap
    >   onto a row that exists, and the head is not the last row above an alternate screen;
    > - the head's last token has no whitespace, quote or bracket after it apart from space padding, and the existing
    >   tokenizer recognizes it as a path (a plain word before an absolute path is not a cut) that ends exactly there,
    >   with nothing stripped from its end (sentence punctuation, a `:line:column` suffix) and no trailing colon;
    > - the tail's first token has only space indentation before it and does not begin with `,`, `;`, `!`, `?` or `:`,
    >   with `~/`, or with a divider: three or more glyphs in a row, in any mix, from Unicode's Box Drawing and Block
    >   Elements blocks and the ASCII `-`, `=`, `_`, `*` and `~`;
    > - that token is longer in terminal columns than the head's unused columns minus a four-column right-margin
    >   allowance;
    > - the existing tokenizer recognizes the joined token.
    >
    > Both checks read the full line, so URI chunk exclusions and diagnostic suffixes still apply. Both halves share the
    > whole target and mapped range, with padding and indentation left out of the target. Consecutive possible hard cuts
    > are left unchanged rather than reconstructing a three-row path. Terminal wrap handling and the 8192-unit bound
    > (R-1A6GH) remain in force.
    >
    > The head and tail exclusions exist because the fit rule cannot tell a cut from a TUI's own hard-wrapped output,
    > whose full-width rows end in a sentence or label and whose next row can be another path or a drawn rule. A tail
    > may still start with `/` or `.`, since a program may break a path before a slash or a hidden name's dot; a path
    > broken right after a `.`, another sentence mark or a colon (a `:line` location included) is not joined, because
    > its head reads as finished there. Fewer than three divider glyphs never count, since a file name may start with
    > one or two dashes or underscores.
  - Proposed detail:
    > A deliberate exception reconstructs one isolated pair of rows broken by a program rather than the terminal. All of
    > these must hold:
    >
    > - neither row is part of a soft wrap: the head neither continues the row above nor wraps, the tail does not wrap
    >   onto a row that exists, and the head is not the last row above an alternate screen;
    > - the head's last token has no whitespace, quote, bracket or mark R-N67K8 lists after it apart from space padding,
    >   and the existing tokenizer recognizes it as a path (a plain word before an absolute path is not a cut) that ends
    >   exactly there, with nothing stripped from its end (sentence punctuation, a `:line:column` suffix) and no
    >   trailing colon;
    > - the tail's first token has only space indentation before it and does not begin with `,`, `;`, `!`, `?` or `:`,
    >   with `~/`, or with a divider: three or more glyphs in a row, in any mix, from Unicode's Box Drawing and Block
    >   Elements blocks and the ASCII `-`, `=`, `_`, `*` and `~`;
    > - that token is longer in terminal columns than the head's unused columns minus a four-column right-margin
    >   allowance;
    > - the existing tokenizer recognizes the joined token.
    >
    > Both checks read the full line, so URI chunk exclusions and diagnostic suffixes still apply. Both halves share the
    > whole target and mapped range, with padding and indentation left out of the target. Consecutive possible hard cuts
    > are left unchanged rather than reconstructing a three-row path. Terminal wrap handling and the 8192-unit bound
    > (R-1A6GH) remain in force. The model can also give a row's own path without the join, which the terminal offers
    > when the host reports the joined path missing or unreadable (R-1TGWM). The terminal's view remembers that for the
    > current hover; the model doesn't.
    >
    > The head and tail exclusions exist because the fit rule cannot tell a cut from a TUI's own hard-wrapped output,
    > whose full-width rows end in a sentence or label and whose next row can be another path or a drawn rule. A tail
    > may still start with `/` or `.`, since a program may break a path before a slash or a hidden name's dot; a path
    > broken right after a `.`, another sentence mark or a colon (a `:line` location included) is not joined, because
    > its head reads as finished there. Fewer than three divider glyphs never count, since a file name may start with
    > one or two dashes or underscores.
- **R-7V1TS**, `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, PR 5. Follows from `two-long-paths-joined-as-one.md`.
  - Current summary:
    > A file hover is the link under the pointer: the same link on a redraw keeps its host check, a changed link is a
    > new hover and checks again, and leaving abandons the check.
  - Proposed summary:
    > A file hover is the link under the pointer: the same link on a redraw keeps its host check, a changed link is a
    > new hover and checks again, and leaving abandons the check; a joined path the host can't find or read gives way to
    > the row's own path (R-1TGWM).
  - Current detail:
    > Beyond R-HDDB6: A hover is the link as the grid model finds it under the pointer: its file (the path as printed)
    > and its cells (`files.rs`). A redraw that finds the same link again is the same hover and keeps its host check,
    > including a settled non-actionable result. A changed link (other text over the same cells, a path that grew, other
    > cells) is a new hover and checks again. Leaving drops the check, and dropping its future abandons the request on
    > the helm.
    >
    > The file links key a hover by a `LinkRange`: the grid's link for a terminal, or, for a directly integrated agent's
    > transcript, which has no cells, a transcript row with a byte range of its shown text and the path as printed. The
    > same place and path is the same hover there too; everything after the key (the check, the display, the click and
    > its refusals, the save and the copy) is one code path for both surfaces.
  - Proposed detail:
    > Beyond R-HDDB6: A hover is the link as the grid model finds it under the pointer: its file (the path as printed)
    > and its cells (`files.rs`). A redraw that finds the same link again is the same hover and keeps its host check,
    > including a settled non-actionable result. A changed link (other text over the same cells, a path that grew, other
    > cells) is a new hover and checks again. Leaving drops the check, and dropping its future abandons the request on
    > the helm. One exception: when the host finds no readable file at a path joined over a program's line break, the
    > view takes the row's own path as the link there, which is a new hover with its own check (R-1TGWM).
    >
    > The file links key a hover by a `LinkRange`: the grid's link for a terminal, or, for a directly integrated agent's
    > transcript, which has no cells, a transcript row with a byte range of its shown text and the path as printed. The
    > same place and path is the same hover there too; everything after the key (the check, the display, the click and
    > its refusals, the save and the copy) is one code path for both surfaces.
- **R-MMYJW**, `CONTRACT/terminal-links.md`, PR 6. Follows from `double-click-opens-link-twice.md` ("Record a link press
  only for the first click of a series"). R-7RPY1, R-47Y29 and R-SZ05K keep their texts; the exception is named here.
  The rules carry earlier maintainer decisions, so the change gets an entry in `spec-lore/HISTORY.md` that names
  R-MMYJW, R-M5XPE, R-7RPY1 and R-47Y29, dated 2026-12-24, with the outcome as its source.
  - Current summary:
    > Terminal http(s) links open on click with no confirmation unless set to pass clicks on only (Mac loopback:
    > R-47Y29).
  - Proposed summary:
    > Terminal http(s) links open on click with no confirmation unless set to pass clicks on only (Mac loopback:
    > R-47Y29); a double- or triple-click opens the link once.
  - Current detail:
    > No confirmation or prompt.
  - Proposed detail:
    > No confirmation or prompt. Only the first click of a double- or triple-click can open the link. The later ones
    > open nothing and, as an exception to R-7RPY1 and R-47Y29 (R-SZ05K), get no explanation, except that a link still
    > held back after a refusal is refused again.
- **R-M5XPE**, `CONTRACT/file-links.md`, PR 6. Follows from `double-click-opens-link-twice.md` ("Record a link press
  only for the first click of a series"), which covers file links too. The summary stays. The rule carries maintainer
  decisions of 2026-12-13 and 2026-12-22, so the history entry for R-MMYJW names it as well.
  - Current detail:
    > A click before the disclosure is presented does nothing (unless the painted disclosure was clipped or covered,
    > R-FAJVX). To transfer or open the file, the user presses while that hover's disclosure is fully visible and
    > uncovered and has been presented on screen that way, then releases on the same link before the disclosure is
    > replaced. The link text must stay unchanged from hover. A disclosure drawn clipped or covered starts the wait
    > again: once it is back in full view, a click does nothing until a frame showing it whole has been presented. The
    > press closes the card. A partial redraw that changes the link text withdraws transfer and opening permission even
    > if the terminal library retains its old target. A cover over the disclosure from another Farhelm surface, such as
    > an approval card, a tunnel-error notice, or a display-only indicator (quick-launch sequence pill, launch pill,
    > keyboard-focus tooltip), blocks the click if observed at press or release.
  - Proposed detail:
    > A click before the disclosure is presented does nothing (unless the painted disclosure was clipped or covered,
    > R-FAJVX). To transfer or open the file, the user presses while that hover's disclosure is fully visible and
    > uncovered and has been presented on screen that way, then releases on the same link before the disclosure is
    > replaced. The link text must stay unchanged from hover. A disclosure drawn clipped or covered starts the wait
    > again: once it is back in full view, a click does nothing until a frame showing it whole has been presented. The
    > press closes the card. A partial redraw that changes the link text withdraws transfer and opening permission even
    > if the terminal library retains its old target. A cover over the disclosure from another Farhelm surface, such as
    > an approval card, a tunnel-error notice, or a display-only indicator (quick-launch sequence pill, launch pill,
    > keyboard-focus tooltip), blocks the click if observed at press or release.
    >
    > In a terminal, only the first click of a double- or triple-click can transfer, open or copy the file. The later
    > ones do nothing and, as an exception to R-FAJVX, get no explanation, except on a file whose disclosure is held
    > back over the pointer. A directly integrated agent's transcript judges each click on its own, as an exception to
    > R-Z6HX9.
- **R-DVRZ1**, `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, PR 6. Follows from `double-click-opens-link-twice.md`
  and `option-click-link-sends-arrow-keys.md` ("Skip the cursor move when a link press is pending"). The maintainer
  confirmed this rule on 2026-12-22, so the change gets an entry in
  `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md`, dated 2026-12-24, with the two outcomes as its source.
  - Current summary:
    > A terminal link click requires one undisturbed primary press and release on the same link; any other mouse press
    > or non-left release anywhere in the window, or hiding the tab, cancels pending link presses, selection drags in
    > progress and drag-notice tracking without disturbing PTY mouse reporting. Text the press itself selected (a
    > double-click, triple-click or Shift-click) is still copied.
  - Proposed summary:
    > A terminal link click requires one undisturbed primary press and release on the same link, the first of a click
    > series; any other mouse press or non-left release anywhere in the window, or hiding the tab, cancels pending link
    > presses, selection drags in progress and drag-notice tracking without disturbing PTY mouse reporting. Text the
    > press itself selected (a double-click, triple-click or Shift-click) is still copied. A quick Option-click
    > (Alt-click) on a link Farhelm would act on goes to the link and doesn't move the program's cursor.
  - Current detail:
    > Beyond R-Y6G4A, R-AKPGS and R-5QGED: Like a directly integrated agent's transcript (R-NFHM0), a terminal link
    > click requires a single undisturbed primary press and its matching release on the same link. Any other mouse press
    > (capture phase) or non-left release anywhere in the window cancels pending link presses, selection drags in
    > progress, and drag-notice press tracking while leaving PTY mouse reporting (`self.reporting`) and a new left
    > press's capture-phase visibility check undisturbed. Switching away from a main terminal or shell tab
    > (`AttachedTerminal::tab_hidden`) cancels the same gesture state. It also clears the last-painted grid record
    > (R-ESYF1) and stops the terminal being the voice target (R-2P4J5), which an interrupted gesture does not.
    >
    > A canceled drag is not a completed selection (R-D132T, R-TASG4): it ends uncopied and its highlight goes, even if
    > it began with a double-click and has since grown. Text that a double-click, triple-click or Shift-click selected
    > at the press is complete, so canceling the gesture copies it and leaves it selected.
  - Proposed detail:
    > Beyond R-Y6G4A, R-AKPGS, R-MMYJW and R-5QGED: Like a directly integrated agent's transcript (R-NFHM0), a terminal
    > link click requires a single undisturbed primary press and its matching release on the same link. Only the first
    > press of a click series can open a link, so a double- or triple-click opens it once; a repeated click on a web
    > link held back by a refusal, or on a downloadable file whose display is held back over the pointer, is refused
    > again. A quick Option-click (Alt-click) on a link that Farhelm would act on goes to the link and doesn't move the
    > program's cursor. Any other mouse press (capture phase) or non-left release anywhere in the window cancels pending
    > link presses, selection drags in progress, and drag-notice press tracking while leaving PTY mouse reporting
    > (`self.reporting`) and a new left press's capture-phase visibility check undisturbed. Switching away from a main
    > terminal or shell tab (`AttachedTerminal::tab_hidden`) cancels the same gesture state. It also clears the
    > last-painted grid record (R-ESYF1) and stops the terminal being the voice target (R-2P4J5), which an interrupted
    > gesture does not.
    >
    > A canceled drag is not a completed selection (R-D132T, R-TASG4): it ends uncopied and its highlight goes, even if
    > it began with a double-click and has since grown. Text that a double-click, triple-click or Shift-click selected
    > at the press is complete, so canceling the gesture copies it and leaves it selected.
- **R-5QGED**, `CONTRACT/terminal-links.md`, PR 6. Follows from `copy-key-suppresses-drag-notice.md` ("say so in the
  rule"). The summary stays. An entry in `spec-lore/HISTORY.md`, dated 2026-12-24, records it with R-35JH4 as an
  exception to R-8E0C9 and R-V4P1S, with the outcome as its source.
  - Current detail:
    > The notice says the program handles selection itself: use its own copy command, or hold the forcing modifier while
    > dragging. It appears on every such drag. For a Codex session's agent terminal it names Codex's own copy key
    > instead. It is guidance about the program, not a report of a clipboard failure. Any completed OSC 52 write to the
    > clipboard or primary selection suppresses it during the grace window.
  - Proposed detail:
    > The notice says the program handles selection itself: use its own copy command, or hold the forcing modifier while
    > dragging. It appears on every such drag, with the exceptions below. For a Codex session's agent terminal it names
    > Codex's own copy key instead. It is guidance about the program, not a report of a clipboard failure. Any completed
    > OSC 52 write to the clipboard or primary selection suppresses it during the grace window, and so does a press in
    > that terminal or the terminal ceasing to take input. A key press doesn't, the copy key included, nor does a click
    > elsewhere in Farhelm: as an exception to R-8E0C9, whether the user has moved on is judged from the end of the
    > grace window. The notice is dropped, not delayed, when at that moment a dialog or menu holds the keyboard, that
    > terminal's link destination display is open, or that terminal is not on screen.
- **R-35JH4**, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 6. Follows from the same outcome. The summary stays.
  - Current detail:
    > Beyond R-GF2M4 (things the user did not start never open over their work): every open carries the mark
    > (`focus::Mark`) its feature took when the user acted, and the layer manager refuses an open once the user has
    > moved on since that mark.
  - Proposed detail:
    > Beyond R-GF2M4 (things the user did not start never open over their work): every open carries the mark
    > (`focus::Mark`) its feature took when the user acted, and the layer manager refuses an open once the user has
    > moved on since that mark. The drag-copy notice takes its mark later, when its grace window ends (R-5QGED): the
    > user's own drag raises it, a copy key pressed right after the drag is when it is needed, and it takes no focus and
    > lets the pointer through.
- **R-GJ3JZ**, `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, PR 7. Follows from
  `top-message-click-acts-underneath.md`; no rule says today what a click on the message does.
  - Current summary:
    > Saves and the copy share one status line: a success never replaces a showing failure; progress returns when a line
    > leaves mid-run; a refused click clears it.
  - Proposed summary:
    > Saves and the copy share one status line: a success never replaces a showing failure; progress returns when an
    > outcome leaves mid-run; a refused click clears it; a click on it only puts it away.
  - Current detail:
    > Beyond R-9XT34 and R-NY7J3: a terminal's saves and its copy share one status line (`files/download.rs`; a direct
    > agent's surface uses the same line, R-Z6HX9), and they overlap, so the line keeps a precedence rather than showing
    > whatever finished last. A success (a save's "Saved to", the copy's "Copied to clipboard" or its skipped notice)
    > that finishes while a failure shows is not shown: the failure stays until the next press, download or copy. When a
    > success fades, or a failure is pressed away, while the copy or a save still runs, the line says "Copying…" (the
    > copy is named when both run) or "Downloading…" again rather than going blank. A refused click still clears the
    > line outright.
    >
    > Why: a failure is the user's only explanation for a transfer that did nothing, and a later success fading it away
    > left none; a blank line while a save runs reads as nothing in progress. A hidden success's work is still done: the
    > file is in Downloads, or the contents are on the clipboard; a hidden skipped notice loses only the news that the
    > copy stood down for a newer one (R-1JGRX).
  - Proposed detail:
    > Beyond R-9XT34 and R-NY7J3: a terminal's saves and its copy share one status line (`files/download.rs`; a direct
    > agent's surface uses the same line, R-Z6HX9), and they overlap, so the line keeps a precedence rather than showing
    > whatever finished last. A success (a save's "Saved to", the copy's "Copied to clipboard" or its skipped notice)
    > that finishes while a failure shows is not shown: the failure stays until the next press, download or copy. When a
    > success fades, or a failure is pressed away, while the copy or a save still runs, the line says "Copying…" (the
    > copy is named when both run) or "Downloading…" again rather than going blank. A refused click still clears the
    > line outright.
    >
    > A click on this line, or on a refused click's explanation in its place, puts it away and reaches nothing under it:
    > no link opens, nothing is selected, the program gets no press and focus stays. A progress line put away this way
    > stays away until a save or copy starts or ends. The wheel still scrolls the surface beneath. The line also keeps
    > the pointer from the text under it, so a link there can be hovered again only once the line is gone (accepted).
    > While an explanation is raised above the approval cards it takes no input (R-FV5SS).
    >
    > Why: a failure is the user's only explanation for a transfer that did nothing, and a later success fading it away
    > left none; a blank line while a save runs reads as nothing in progress. A hidden success's work is still done: the
    > file is in Downloads, or the contents are on the clipboard; a hidden skipped notice loses only the news that the
    > copy stood down for a newer one (R-1JGRX).
- **R-ARNEJ**, `crates/farhelm-supervisor/src/grid/CONTRACT.md`, PR 8. Follows from
  `cleared-scrollback-moves-selection.md`.
  - Current summary:
    > History is never skipped: the viewer gets every line from the one it is owed, or a `history_reset` and the held
    > history when that line is gone or history changed shape.
  - Proposed summary:
    > History is never skipped: the viewer gets every line from the one it is owed, or a `history_reset` and the held
    > history when that line is gone or history changed shape; when no lines are held, an empty `history` gives it the
    > next line's number (detail).
  - Current detail:
    > Beyond R-1Q9ZE: lines are numbered by the vendored emulator's count of lines scrolled into history, and the viewer
    > is sent every line from the one it is owed, unless that line scrolled off the far end or history changed shape (a
    > rebuild or a size-changing resize, which the runtime counts; an erasure, which the emulator counts; or a redefined
    > palette entry, which recolors rows already sent). In those cases it is sent `history_reset` and the history held.
  - Proposed detail:
    > Beyond R-1Q9ZE: lines are numbered by the vendored emulator's count of lines scrolled into history, and the viewer
    > is sent every line from the one it is owed, unless that line scrolled off the far end or history changed shape (a
    > rebuild or a size-changing resize, which the runtime counts; an erasure, which the emulator counts; or a redefined
    > palette entry, which recolors rows already sent). In those cases it is sent `history_reset` and the history held.
    > When no history is held after a reset or at an attach, and lines have scrolled off before, an empty `history`
    > message tells the viewer the next line's number. Without it the viewer would number the screen from zero and
    > renumber it at the next line, which moves a selection.

The supervisor's grid module (`crates/farhelm-supervisor/src/grid/CONTRACT.md`) also gains
`crates/farhelm-supervisor/src/service/core` in its `depends` list, in PR 8: `grid_stream.rs` uses it today and
`scripts/spec-for check` warns about it.

Other manifest edits:

- `crates/gui/farhelm-grid-model/CONTRACT.md`, PR 1: an allowance of kind `summary` for `CONTRACT.md`. The summary has
  about 10 bytes free under its 2.5 KB cap, and PRs 1 to 3 take it to about 2.7 KB. Reason: "what ends a printed address
  or path (R-D3RVW, R-E1B0S) and how the length bounds apply to addresses (R-1A6GH) take the summary over the 2.5 KB
  cap; left for summary maintenance", with the measured size.
- `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, PR 5: `wire_depends` gains `crates/farhelm-supervisor/src/service`,
  because the fallback relies on what that module's `io_status` means by `NotReadable`.
- The same file, PR 7: an allowance of kind `size` for `CONTRACT.md`, which stands at exactly its 15.0 KB budget.
  Reason: "what a click on the message line does (R-GJ3JZ) takes the file past 15.0 KB; left for spec maintenance", with
  the measured size. If another plan has added one by then, extend it.

Tests named in the outline are added to `enforced_by` of the rule they check. No new rule is needed.

### Concerns

- R-3BX7G (helm and supervisor messages): yes, PR 8. The supervisor sends an existing message, an empty `history`, where
  it sent nothing. `crates/farhelm-proto/src/grid.rs` already allows it and a fixture pins it, so the format and the
  protocol version stay. An older app accepts it; an older supervisor leaves today's behavior.
- R-6D400 (running terminal and agent hosts): no. The number comes from the supervisor's own emulator; no host frame,
  replay or stored screen changes.
- R-RDJKN (release site, web and feedback): no. Nothing is fetched from or sent to them.
- R-ZM4W8 (what survives a restart): no. The one new piece of state lasts for a hover.
- R-QMPWJ (older sessions): no. Sessions started by an older version stream the same way.
- R-C5698 (installer, updater and release): no.
- Does an older or newer component see something else? Yes, the empty `history` message above. No format, field or
  fixture changes.
- Does it change what survives a restart or what a running session needs after an update? No.
- Does it change the installer's or updater's layout, the Mac bundle or the release site? No.
- Does it change the CLI that agents are taught, or what an agent sees in its terminal? No to the CLI. A program no
  longer gets arrow keys from an Option-click that opened a link, nor a click on the top message.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No. PR 5 asks the
  host about one more path, through the same check. What may open is still decided by `web_target` and the file
  disclosure.
- Does it add a per-harness or per-provider branch? No.

## Release note

No release note needed.
