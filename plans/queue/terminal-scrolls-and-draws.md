# The terminal scrolls and draws correctly

The wheel scrolls by the intended distance and also works on a terminal that has lost its connection. Terminals and
wrapped Hebrew or Arabic text show what was really written, and moving the mouse no longer counts as typing.

## Goal

- On Linux, a slow touchpad or high-resolution wheel movement over a program that takes the wheel sends it a step only
  once a whole line has added up, and at most one per event.
- On Linux, one click of an ordinary mouse wheel scrolls a terminal's history one third as far as today: one step of the
  size the code documents.
- A terminal that lost its connection while its program was taking the wheel still scrolls through the output it kept,
  and sends nothing.
- A program that asked to hear about focus is told that its terminal lost focus when the user steps to another tab of
  the session, and that it has it again when the user steps back and the terminal takes the focus.
- A terminal's scrollbar and underlined link do not stay lit after a tab switch when the pointer has moved away.
- Changing the text size redraws a disconnected terminal's kept screen and history at the new size at once.
- Moving the mouse with no button held, over a program that tracks all motion, still reaches the program. It keeps the
  selection and the scroll position, and does not stop a dictated message from being submitted.
- No single character that a program prints can stop a terminal from being shown, also after the terminal's limit on
  links and marks is used up.
- When Farhelm reads the screen as text, a tab over blank cells reads as a tab, whatever styling those cells keep.
- A program that deletes more characters than are left on the line loses only those from the cursor on.
- A wrapped Hebrew or Arabic paragraph reads from its first row to its last, in replies, dialogs, notices and approval
  cards. On Linux, none of it is drawn outside its box. Text that reads left to right wraps exactly as today. The
  message the user is typing wraps by code of its own and is not part of this.
- A closed chat row in Hebrew or Arabic that is too long for the pane shows as much of its beginning as fits.

## Outcomes

Every outcome is `fix code`.

- `smooth-scroll-sends-full-steps.md`, PR 1. Add up fractional lines the way pixels are added up, without the pixel
  damping, and send a step only when a whole line is reached. Add a test with fractional lines.
- `wheel-notch-scrolls-history-threefold.md`, PR 1. Divide line-based wheel movement by the platform's three lines on
  Linux before applying the distance, and make the tests use the value the platform sends.
- `wheel-dead-on-disconnected-terminal.md`, PR 1. When not live, fall through to scrolling the kept screen locally, plus
  a test.
- `tab-switch-sends-no-focus-report.md`, PR 2. Report the lost focus when a tab is hidden, plus a test. Combined with
  the next one, as its entry asks.
- `scrollbar-stuck-after-tab-switch.md`, PR 2. Reset the hover state in `tab_hidden`, plus a test.
- `text-size-step-garbles-kept-screen.md`, PR 3. Drop the cached shapes in `set_metrics` when the metrics change, plus a
  test. Size gate: if this fix's diff goes over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
  maintainer.
- `pointer-motion-counts-as-typing.md`, PR 4. Send buttonless motion without the typing side effects, plus a test.
- `wide-keycap-past-cap-breaks-terminal-view.md`, PR 5. Never send a single plain character as two columns wide: send it
  one wide and leave the next column blank. Extend the hostile-text test with this case. The entry allows the endless
  fast retry to be handled separately; this plan leaves it out.
- `screen-text-tab-over-styled-blanks.md`, PR 6. Treat an empty zero-width list as blank, as the snapshot code does, and
  add one test row.
- `delete-characters-overrun-erases-left.md`, PR 7. Cap the count at the columns from the cursor to the edge, with a
  test and the matching patch-file and vendor README entries.
- `right-to-left-paragraph-lines-reversed.md`, PR 8. Break the text in reading order and shape each line by itself, in
  the vendored text layout, as its own patch layer. About 250 lines. The plan gets the same result by another method,
  given under the planner's decisions.
- `right-to-left-row-cut-to-few-characters.md`, PR 9. Search for the longest prefix whose measured width fits, instead
  of asking which character is at the edge.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

**The maintainer's, all on 2026-12-24**

- The terminal's keys, links, scrolling and text should be right in the cases programs really use: "Fix all but the four
  that need a rare mode or a half-erased wide character". Those four are not in this plan.
- "Fix them all" for the separate, ordinary bugs: "Right-to-left wrapping is the largest, at about 250 lines." This
  replaces the earlier choice to leave right-to-left wrapping for before a Linux release.
- "Fix all" where one oversized or failed thing breaks everything around it.
- "Fix them all" where the screen should catch up once the situation it describes is over.
- "Fix the six small ones, drop the rest" for internal loose ends. The tab reading is one of the six.
- The text size fix was recorded without asking, because R-KG94Z already states the behavior.

**The planner's**

- _A line for a program is a whole platform line, not a wheel notch._ The outcome asks for a step "when a whole line is
  reached". An ordinary Linux notch arrives as three lines in one event and stays one report, as today. The same turn in
  small pieces can give up to three reports. Dividing by three there too would go beyond the outcome.
- _Only the program branch of the wheel handler checks for a live terminal._ Everything else already works on a kept
  screen. On the alternate screen the history stays hidden, so the wheel still moves nothing there.
- _Wheel turns, presses, releases and drags sent to a program keep counting as input._ The outcome names motion without
  a button only.
- _Rows are picked from the glyphs already shaped, not shaped again._ The outcome says "shape each line by itself". A
  row cut out of the text no longer has the isolate that opened on an earlier row, so shaping it alone would guess its
  direction anew and could reorder its punctuation. The characters of one stretch of text keep their order among
  themselves whether the shaper sees the stretch or the whole line, except for blanks at the end of a row, which are
  handled. Each row then stands by itself, as the outcome asks. If this fails for a case the tests find, shape that
  row's text again with its open isolates restored, still in the same function and patch layer.
- _Text drawn outside a sentence is covered too._ On Linux such a value lands outside its box when it wraps. The finding
  names the same cause, and the same step repairs it.
- _Left-to-right text keeps today's path._ The new step runs only for text whose glyphs do not already follow the text,
  so ordinary text costs one check.
- _Looking up a place in the text of a right-to-left row stays approximate._ GPUI's `position_for_index` and
  `wrapped_text` assume that a row starts with its lowest byte. Nothing in Farhelm calls them for wrapped text, and
  making the first one right would also need a new `x_for_index`. Finding the text under the pointer, which links use,
  goes by position and works.
- _A closed row that is too long is cut by one search, whatever its direction._ The outcome asks for the search without
  naming a direction, and two methods in one function would need a test for which one applies.
- _The text size fix and the tab reading have PRs of their own._ They share no code with a neighbor, and the first has
  its size gate.
- _The retry after a failed attach stays._ With this fix no known cell makes the attach fail.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-D30DP,
  R-V21EK.

## Implementation outline

### PR 1: the wheel

All in `crates/gui/farhelm-input-mapping/src/pointer.rs` and `crates/gui/farhelm-gui/src/terminal/attached.rs`.

- `WheelAccumulator::consume` returns `WheelUnit::Lines` amounts as they come. Add them to `partial`, return the whole
  part and keep the rest, as the pixel case does, but without dividing by the cell height and without the 0.3 factor.
  The remainder is always below one line, so a nonzero result has the event's own direction and the caller's button
  stays right. The first event of an ordinary notch still gives its three lines, times Alt's factor, at once.
- `wheel_pixels` treats one line as one notch. Off the Mac, divide a line amount by a named constant of 3 first, whose
  comment points at `SCROLL_LINES` in `vendor/gpui_platform_linux/src/linux/platform.rs`. That constant is private to
  its crate, so it cannot be imported. The Mac path stays, because that platform has no such factor.
- `AttachedTerminal::wheel` returns early when the wheel is the program's and the terminal is not live. Take the program
  branch only when the terminal is live and has an attachment. Otherwise fall through to the local scrolling below it.
  Correct the doc comment.
- Not built: a wheel setting, momentum, or a change under `vendor/`.
- Tests: fractional lines of 0.4 send nothing until the third, also in the other direction and after a change of
  direction (`farhelm-input-mapping/src/tests.rs`). A Linux notch of 3 lines gives one step's distance and a Mac line
  the same as today (`wheel_pixels_keeps_the_old_distances`). `Harness::wheel` in `attached/tests.rs` takes notches and
  feeds 1 per notch, a value Linux never sends; make it feed 3 on Linux. A disconnected terminal with mouse reporting on
  and history scrolls by wheel and sends nothing, next to
  `a_stalled_snapshot_still_selects_and_copies_and_sends_nothing`. In `session_pane/unavailable_tests.rs`, a wheel turn
  over the same terminal under the unreachable card neither scrolls nor sends. Until now the early return protected that
  case too; afterwards only the cover over the terminal does.
- R-VW7J4 gives the wheel back to the terminal only after the program exits. It gets the disconnected terminal in the
  same PR; see "Must change". A terminal under the card of an unreachable host stays inert, as today (R-WHJ9X).
- Add `implements_rules = ["R-VW7J4"]` to the manifest in `crates/gui/farhelm-input-mapping/CONTRACT.md`, whose
  `wheel_goes_to_program` decides half of that rule.
- Correct the comments of `consume` and `wheel_pixels` that call a line amount a notch.
- Rules: R-VW7J4 (changed), R-CAP7W, R-DQE5Y, R-7BF1B, R-WHJ9X, R-QT6HH, R-AKPGS.
- Changelog: `kind: fixed` for the disconnected terminal. The two Linux wheel fixes go into its further paragraphs as
  context, since no Linux app is released.

### PR 2: hidden tabs

- `AttachedTerminal::tab_hidden` is the one place every tab switch goes through (`TerminalSet::show_tab`). There, set
  `window_focus` to false and call `report_focus(false, cx)`, which already sends only a change and only to a live
  program that asked. The next `render` works out the real focus and reports it. A stream that attaches again while the
  tab is hidden uses `window_focus`, which is then false.
- In the same function clear `pointer_over` and call `hover_link_at(None, cx)`. The pointer's next move over the shown
  terminal sets both again. Correct the docs of `tab_hidden` and `report_focus`.
- Not built: focus or hover reports from hidden terminals, or a second record of which tab is shown.
- Tests, in `terminal/set/tests.rs`: with an agent terminal that asked for focus reports and one shell tab, stepping
  away sends focus lost and stepping back sends focus gained. The existing focus test keeps both terminals drawn and so
  misses this. After a hover, a step away and a pointer that moved off, stepping back shows neither the bar nor an
  underline.
- Rules: R-CAP7W, R-7V1TS, R-HDDB6, R-E8249, R-7RPY1, R-ESYF1, R-DVRZ1, R-2P4J5, R-6A4K7.
- Changelog: `kind: fixed`.

### PR 3: text size on a kept screen

- `TerminalView::set_metrics` (`crates/gui/farhelm-gui/src/terminal.rs`) calls the existing `invalidate_shapes` when the
  metrics differ from the old ones. That covers the screen rows and the shown history rows. Say so in the doc of
  `invalidate_shapes`, which today names only the color change.
- Not built: anything that waits for the program's resized screen.
- Test, in `terminal/tests.rs`: draw a screen with history shown, change the metrics, draw again with no output, and
  compare the shaped pieces' font size. Add it to `enforced_by` of R-KG94Z, which no test held in this case.
- Size gate: about 100 lines, as under "Outcomes". Going over it is a block.
- Rules: R-KG94Z, R-1G35Z, R-7V91N, R-WNZFC, R-WQ1JJ, R-QT6HH, R-48MNQ, R-VE9DD.
- Changelog: `kind: fixed`.

### PR 4: pointer motion is not typing

- `mouse_report` in `terminal/attached.rs` ends in `send_user`, which counts the input, follows the bottom and clears
  the selection. For a move with button -1 call `send` instead, as focus reports do. The checks for a live and usable
  terminal come before that in `mouse_report` and stay. Correct the docs of both functions.
- R-D30DP says which input stops the automatic Enter. It gets the exception in the same PR; see "Must change". Add
  R-KAMR0 to `implements_rules` in `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`: this module decides which mouse
  events reach the program, and nothing routes that rule to it today.
- Not built: a change to presses, releases, drags or wheel turns, or to the report itself.
- Tests: with mode 1003 on, history scrolled back and a selection, motion sends its report, and the view and the
  selection stay. A drag with a button held still brings the view to the bottom. In `terminal/attachments/tests.rs`,
  beside `typing_during_a_voice_upload_keeps_the_paste_but_suppresses_enter`, reported motion during the upload leaves
  the Enter in place.
- Rules: R-D30DP (changed), R-KAMR0 (the precedent), R-D132T, R-TASG4.
- Changelog: `kind: fixed`.

### PR 5: a keycap after the limit

- `row_from_cells` in `crates/farhelm-supervisor/src/grid_output.rs` has a branch for one printable ASCII character with
  no marks. It asks for `!wide`, so the same character in a wide cell falls through and goes out two columns wide. Drop
  that condition. The cell then goes out one column wide like any plain character, and the top of the loop already
  paints or skips the leftover spacer cell. Say in a comment why `wide` is ignored there, and correct the module docs,
  which say that a wide character is always a run of its own.
- The message format and its check in `Run::validate` (`crates/farhelm-proto/src/grid.rs`) stay. That check refuses
  every message this changes, so no valid one is lost.
- Not built: a bounded retry after a stream failure, or a change to how wide the emulator makes the cell.
- Test: `hostile_text_packs_into_messages_a_client_accepts` (`grid_output/tests.rs`) gains the keycap after the 64 MiB
  limit. Take the whole limit with one oversized link through `ExtraStorage::link`, as the vendored
  `emoji_selector_layout_survives_the_extra_storage_cap` does, and then feed the keycap as output. If that cannot be
  reached from the supervisor's crate, build the cell by hand: a digit marked wide with no marks, and its spacer.
  Filling the limit with output would take over 25,000 links.
- Rules: R-CAP7W, R-Q0KMA, R-GPT7A, R-VMZVR, R-29ZYE, R-ZNM9G, R-N3SAM.
- Changelog: `kind: fixed`.

### PR 6: a tab over styled blanks

- `is_blank` in `crates/farhelm-terminal-emulator/src/screen.rs`: also accept an empty list of marks, as `extra_empty`
  in `snapshot/v1/paint.rs` does. A cell with a link or an underline color has such a list.
- Test: `tabs_read_as_their_spans` (`crates/farhelm-terminal-emulator/tests/screen.rs`) gains a row with blanks printed
  under a link, a carriage return and a tab. Run `screen_fixtures_read_the_same_from_the_emulator` too, since status
  detection reads this text.
- Rules: R-DRWQE, R-3TAKK.
- Changelog: `kind: none`, since nobody is known to see a difference.

### PR 7: deleting past the end of a line

- `delete_chars` in `vendor/alacritty_terminal/src/term/mod.rs` caps the count at the row's width. Cap it at the columns
  from the cursor to the edge, as `insert_blank` and `erase_chars` do, with a "Farhelm patch" comment.
- Change `vendor/patches/alacritty_terminal-0.26.0.diff` with the tree, and follow `vendor/README.md`, "Checking a tree
  against upstream, and upgrading", to show that they agree. Add a record under "Per-patch records for upstream reports"
  in the form of its neighbors. The new hunk moves later hunk headers, which other records quote; correct those.
- Also in `vendor/README.md`: in the introduction, "nine bug fixes" becomes "ten bug fixes". Under "Bug fixes", "Three
  of the nine" becomes "Three of the ten", "The other six" becomes "The other seven", and the list in parentheses gains
  "the character-deletion fix". Under "Checking a tree against upstream, and upgrading", add `Term::delete_chars` to the
  patched code to check in an upgrade.
- Test, beside the vendored ones: ten columns with `abcdefghij`, the cursor on `i`, delete five. The row reads
  `abcdefgh` and two blanks. Fails today. Run the vendored crates' tests as `.agents/validation.md` lists them.
- Rules: R-CAP7W, R-N3SAM, R-5JYNS, R-WT484. R-PT2FR's list of accepted differences does not name this case.
- Changelog: `kind: fixed`.

### PR 8: right-to-left rows in reading order

- `LineLayoutCache::layout_wrapped_line` (`vendor/gpui/src/text_system/line_layout.rs`) shapes the text as one line and
  cuts it from the left. Two kinds of text need more: text whose glyphs do not follow the text's order, and text whose
  positions fall. `ShapedGlyphs` in the same file already records the order per run (`GlyphIndexOrder`, with `combine`
  to join runs); use that and add only a check for falling positions. For such text:
  1. Order the glyph clusters by their place in the text, with positions added up from their widths.
  2. Run the unchanged `compute_wrap_boundaries` on that, without the line limit. It yields where each row starts in the
     text. Without a boundary, return the line as it was shaped: `paint_line` draws a single row by position and gets it
     right today. With a line limit, still build all the rows in step 3, but report only the boundaries within the
     limit. The last visible row then begins with the words that come next, and the rest runs on to its right, where the
     box clips it, as for left-to-right text.
  3. Build the line again as its rows one after another. Each row holds its own clusters in drawing order, moved
     together, with the row's trailing blanks at its right end. The first glyph drawn in a row is its boundary. Runs
     keep their font, and are built with `ShapedGlyphs::push`, which keeps the recorded order right.
- Positions then rise through the whole line, so painting, backgrounds, alignment, `index_for_position` and Farhelm's
  own reading of drawn lines (`Probed::lines` in `host_text.rs`) place everything as they are. The colors and underlines
  of a styled part inside right-to-left text can still be wrong, as today; that is not part of this.
- It is a new patch layer, `vendor/patches/gpui/right-to-left-wrap/`, changed together with the tree. `vendor/README.md`
  gets its table row, description, apply step, modified-file notice and test command, and `.agents/validation.md` the
  test's name. The changed files and the new test carry the "Modified for Farhelm" header. The description says that
  `position_for_index` and `wrapped_text` stay approximate in right-to-left rows.
- `vendor/gpui/Cargo.toml` sets `autotests = false`, so the new test needs its own `[[test]]` entry there, with
  `required-features = ["test-support"]`. The entry is part of the patch layer.
- `HostSentence` stays as it is. An approval card still needs the isolate, to keep commands, flags and addresses left to
  right. Update the comments that call the reverse order accepted or give the box as the reason: the module docs and
  `by_first_letter` in `host_text.rs`, `wrapping` in `approvals/card.rs`, and the two test docs in `host_text.rs` and
  `approvals/card_tests.rs`.
- This settles most of the still queued `review_feedback_queue/approval-hides-right-to-left-prompt.md`. Narrow that file
  and its line in `INDEX.md` to what is left: a sentence that mixes Hebrew and file names on a directly integrated
  agent's surface can show its parts in the wrong order within one row. Its archived outcome stays as it is.
- Not built: a new text engine, alignment of right-to-left paragraphs to the right, or caret movement in right-to-left
  text.
- Tests: a new integration test in `vendor/gpui/tests/`, in the manner of `mixed_font_ellipsis.rs`, with made-up widths
  and drawing order. It checks the rows' text, a mixed line, trailing blanks, falling positions, the text under a point
  in the second row, and that left-to-right text gives the same boundaries. With a limit of two lines the second row
  shows the same text as without one, and with a limit of one line the first row does. Launch progress, menu titles,
  session titles and one-line help have such limits. Upstream's `test_wrap_right_to_left_text` tests
  `compute_wrap_boundaries` alone and stays.
- Tests in `host_text.rs`, with the real text system: every byte of one row of a long Hebrew value comes before those of
  the next, for prose, a mixed sentence, a left-to-right isolate and a value drawn alone. A link in the second row of
  such a paragraph is hit and underlined where it is drawn. `a_wrapped_right_to_left_value_stays_inside_its_box` asserts
  as its premise that a value without the isolate runs outside; that now stays inside too. Beside
  `rows_are_as_tall_as_they_were_counted` in `direct_agent/tests/tables.rs`, a wrapped right-to-left table cell is as
  tall as it was counted.
- Uncertain: the Mac's text system is assumed to return glyphs from left to right. The step sorts by position and place,
  so another order works too, but only a Mac can show it. Extend
  `on_macos_core_text_keeps_a_sentence_flowing_and_its_host_parts_isolated` for whoever runs it there, and say in the
  report that it was not run.
- GPUI Kit 1.1.0's text views and text selection also read wrap boundaries, and `text/caret.rs` in `gpui-base` takes the
  boundary glyph's byte as the row's first. Farhelm uses none of them (R-BN6N3). Kit's text inputs shape single lines
  and do their own wrapping, so this change does not reach them.
- Rules: R-V21EK (changed), R-SAH7V, R-BHA03, R-3K9DF, R-07RYQ, R-N9C6S, R-QBDF0, R-67S0N, R-TVR0D, R-Z6HX9, R-PW8TS,
  R-NXJE0, R-NFHM0, R-9AFFA, R-V4DS0, R-BN6N3, R-GMSQZ, R-N5DRS, R-47XMQ, R-VE9DD, R-WT484.
- Changelog: `kind: fixed`. `releasing/changelog.d/approval-right-to-left.md`, if still there, says the lines of an
  approval stand in reverse order; correct that sentence. Say in the fragment that the Mac was not checked.

### PR 9: the cut of a closed right-to-left row

- `HostSentence::folded_title` (`host_text.rs`) starts at the character under the pane's edge and shortens from there by
  a quarter at a time. For a title that is too long, search by halves instead for the longest prefix whose shown form,
  with the balanced isolate and the ellipsis, measures no wider than the room. The existing loop body that steps back
  out of an escape and closes the isolate becomes the measured candidate; the lookup by position goes.
- The search needs about 10 measurements for 1,000 characters instead of about 2. The line layout cache keeps them while
  the row stays on screen.
- Not built: a cache, or a shared helper with GPUI's own ellipsis code, which knows neither escapes nor isolates.
- Uncertain: a prefix can become slightly narrower with one more letter, since letters join. The search may then stop a
  letter early. Accept that, as GPUI's own ellipsis does.
- Tests, with the real text system: a Hebrew title slightly wider than the room, and an English one, keep the longest
  prefix that fits, compared with trying every prefix. An escaped character at the cut is still shown whole or not at
  all.
- Rules: R-Z6HX9, R-F20D9, R-NFHM0, R-BHA03, R-3K9DF, R-QBDF0, R-67S0N, R-VE9DD.
- Changelog: `kind: fixed`.

## PR stack

| PR | Bookmark            | Findings                                                                                                         | Rough size | Rule files edited                                                                                                   |
| -- | ------------------- | ---------------------------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-wheel`          | `smooth-scroll-sends-full-steps`, `wheel-notch-scrolls-history-threefold`, `wheel-dead-on-disconnected-terminal` | 100 lines  | `CONTRACT/terminal-links.md`, `crates/gui/farhelm-input-mapping/CONTRACT.md` (manifest)                             |
| 2  | `02-hidden-tabs`    | `tab-switch-sends-no-focus-report`, `scrollbar-stuck-after-tab-switch`                                           | 65 lines   | none                                                                                                                |
| 3  | `03-text-size`      | `text-size-step-garbles-kept-screen`                                                                             | 40 lines   | `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (test name)                                                       |
| 4  | `04-pointer-motion` | `pointer-motion-counts-as-typing`                                                                                | 40 lines   | `CONTRACT/voice-dictation.md`, `spec-lore/HISTORY.md`, `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (manifest) |
| 5  | `05-keycap`         | `wide-keycap-past-cap-breaks-terminal-view`                                                                      | 40 lines   | none                                                                                                                |
| 6  | `06-tab-reading`    | `screen-text-tab-over-styled-blanks`                                                                             | 10 lines   | none                                                                                                                |
| 7  | `07-delete-overrun` | `delete-characters-overrun-erases-left`                                                                          | 40 lines   | none                                                                                                                |
| 8  | `08-reading-order`  | `right-to-left-paragraph-lines-reversed`                                                                         | 250 lines  | `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `spec-lore/crates/gui/farhelm-gui/src/components/HISTORY.md`   |
| 9  | `09-closed-row-cut` | `right-to-left-row-cut-to-few-characters`                                                                        | 45 lines   | none                                                                                                                |

## Dependencies

None. These plans share text or code with this one, and either order works; whoever lands second keeps both changes:

- `keep-dictated-speech.md` (queued) also changes R-D30DP: which terminal a recording goes to, what happens to it when
  nothing is typed, and, in the same sentence as this plan's exception, from when input counts ("from Send (or the
  automatic send's handoff) through upload"). Whoever lands second keeps both: the other plan's opening of that
  sentence, and this plan's "(pointer motion with no button held is not input)" after "any terminal input arrives".
- `files-arrive-whole.md` (queued) adds an early return for the upload strip at the top of the terminal's wheel handler,
  and edits `terminal/attached.rs`.
- `menus-act-on-what-you-chose.md` (queued) also calls `tab_hidden` on a shell terminal when the user leaves its
  session. That terminal then reports the lost focus too, which is right, and reports the focus again once it is drawn
  with it.
- `card-presses-hit-their-target.md` (queued) adds its own GPUI patch layer. `vendor/README.md`, `.agents/validation.md`
  and the `[[test]]` entries in `vendor/gpui/Cargo.toml` can collide. Whoever lands second regenerates its layer on top
  of the other and puts it later in the README's apply order.
- `direct-agent-adaptive-table-widths.md` (queued) edits `host_text.rs`, in `column_breaks`.
- `host-commands-do-not-wait.md` and `hosts-reconnect-with-reasons.md`: the terminal's reconnect code and
  `terminal/attached.rs`. This plan changes nothing about when a terminal reconnects.
- `terminal-links-open-whole.md` and `keyboards-type-their-letters.md`: link, pointer and key handling in
  `terminal/attached.rs` and `farhelm-input-mapping`.
- `voice-stops-and-sends.md`: dictation in the terminal, and host text in the voice messages.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/terminal-scrolls-and-draws`: after claiming the plan, find its directory with
`cargo xtask records path plan/terminal-scrolls-and-draws`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/terminal-scrolls-and-draws/<nn>-<short-name>`. Never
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
`farhelm-plan-terminal-scrolls-and-draws-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-CAP7W: what works over plain SSH works here, wheel and deleting included.
- R-PT2FR: the accepted differences from xterm stay the listed ones.
- R-DQE5Y, R-7BF1B: scrollback stays reachable, whatever program was running, also after the session ended.
- R-BGYHC, R-30C28: a displaced window shows no terminal screen.
- R-KG94Z, R-1G35Z, R-7V91N, R-WNZFC: a text size step shows in every open terminal at once, in whole points.
- R-WQ1JJ, R-0VDWM: the size controls work while a terminal is open, connected or not, and change terminal text only.
- R-QT6HH, R-48MNQ, R-F6GJV, R-X2Z4P: a lost connection keeps the last screen in view, and reattaching is unchanged.
- R-FCWQN, R-QX3VH, R-13JEK: how a lost connection is retried is unchanged.
- R-WHJ9X: a terminal under the card of an unreachable host stays inert, the wheel included.
- R-7V1TS, R-HDDB6, R-ESYF1, R-DVRZ1: link hover and an unfinished press end with the frame they belong to.
- R-E8249, R-7RPY1, R-G9KB0: after a tab switch a link's display is shown again before a click counts, and input acts on
  the frame shown.
- R-AKPGS: file links, other buttons, the wheel and other gestures keep their behavior under link withholding.
- R-D132T, R-TASG4: a selection is made and copied as today; motion only stops clearing it.
- R-4MQ7F, R-76E2N: the user's typing is never gated or delayed.
- R-2P4J5, R-27FD6, R-PPJJJ, R-MC1DX: the rest of dictation stays, and a tab switch still discards a recording.
- R-KAMR0, R-3N5WK, R-X79PX, R-QFDQ8, R-8XZ82, R-AM9XZ, R-46MDH, R-0Y33Y: focus reports and motion without a button
  still never count as attention, and delivery ignores the blocked mark.
- R-Q0KMA: marks past the 64 MiB limit are dropped. This plan keeps that and only makes the result sendable.
- R-GPT7A: how wide emoji are stays the same in the emulator.
- R-DRWQE, R-3TAKK: the screen text format and its tests.
- R-N3SAM, R-HJRFR, R-57NB0, R-3NE5W, R-VT1NV: saved terminal snapshots stay readable, and no golden is made again.
- R-5JYNS, R-1S5V7: a restarted supervisor rebuilds a terminal from its snapshot and the output after it.
- R-VMZVR, R-29ZYE, R-D8EV6, R-HJEGZ, R-DRV2Q, R-BHMV9: the grid stream's format and checks stay the same.
- R-ZNM9G, R-ARNEJ, R-6F2BJ: only true padding is marked as padding, and the viewer gets the whole history and screen.
- R-Z6HX9: a closed row is cut only at the pane's edge, and copying gives all of it. Links on wrapped rows are hit,
  underlined and judged fully visible where they are drawn.
- R-BHA03, R-3K9DF, R-07RYQ, R-N9C6S, R-SAH7V: host text is escaped and isolated by its one element, on both platforms.
- R-QBDF0: no host value closes its isolate, also in a row that is cut.
- R-67S0N, R-TVR0D, R-V4DS0: agent text stays escaped data, on a directly integrated agent's surface and on cards.
- R-F20D9: a closed row takes one line, cut with `…`, and shows its whole first title line once open.
- R-NFHM0: links are hit where the text is painted, only when all of the target is in view, and never in a cut row.
- R-9AFFA: a transcript row's height stays exact from frame to frame.
- R-PW8TS: table rows are as tall as they were counted, right-to-left cells included.
- R-NXJE0: "N more lines" on an approval card counts wrapped rows, and all of the text can be reached.
- R-BN6N3: Farhelm uses Kit only for its root, inputs and named primitives.
- R-WZMRH: the terminal view asks for its own redraws.
- R-GMSQZ, R-N5DRS, R-47XMQ, R-WT484: vendored code changes with its patch file, GPUI stays at its pinned version, and
  no GPL code enters.
- R-VE9DD: tests that depend on text layout use the real text system. The vendored test with made-up widths checks the
  ordering step only.
- R-6A4K7: redraws are requested from handlers and updates.
- R-1CA9Z: one owner per app-wide concern; no second text layout is added.

`crates/terminal-host/` is not touched, so its change policy does not apply.

### Must change

**R-VW7J4** (`CONTRACT/terminal-links.md`), PR 1. Follows from the outcome: "When not live, fall through to scrolling
the kept screen locally". It names the wheel only, because clicks and drags on such a terminal stay as they are.

Current summary:

> R-VW7J4: After the program exits, wheel, clicks and drags act on the terminal itself even if the program was reporting
> mouse input.

Proposed summary:

> R-VW7J4: After the program exits, wheel, clicks and drags act on the terminal itself even if the program was reporting
> mouse input. While the terminal is not live (disconnected, or still catching up after a reconnect), the wheel does
> too, except under the unreachable card (R-WHJ9X).

The rule has no detail text today, only `enforced_by`. Proposed detail:

> A terminal that is not live keeps showing its last screen, and no program hears its input. That covers reconnecting,
> catching up, a stalled or refused attachment and a stream that stopped on an error. The wheel scrolls the history that
> screen can show and sends nothing. A terminal under the unreachable card stays inert (R-WHJ9X).

`enforced_by` gains the new test in `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`.

**R-D30DP** (`CONTRACT/voice-dictation.md`), PR 4. A guard on approvals. The maintainer approved the exact text below on
2026-12-24. The outcome `pointer-motion-counts-as-typing.md` (`fix code`, 2026-12-24) settles the behavior but not the
words: its Assessment names as the defect that moving the mouse "can stop a dictated message from being submitted", and
its Completion criteria say to "Send buttonless motion without the typing side effects". The text gets looser: Farhelm
presses Enter in one case where it held back before. The detail's first and last paragraphs stay.

Current summary:

> R-D30DP: Type nothing for a reported Waiting status at delivery or after a switch, detach or inert state. Show the
> uploaded path or report the interruption. Otherwise paste the preamble and shell-safe path into the original live
> terminal. Skip Enter for unknown status, or if from when Send stops capture (or automatic send hands off) through
> upload any terminal input arrives, a focus-taking layer is open at any point, or marked text is present at either end
> or when the audio is handed over for upload. A missed permission prompt can still receive Enter.

Proposed summary:

> R-D30DP: Type nothing for a reported Waiting status at delivery or after a switch, detach or inert state. Show the
> uploaded path or report the interruption. Otherwise paste the preamble and shell-safe path into the original live
> terminal. Skip Enter for unknown status, or if from when Send stops capture (or automatic send hands off) through
> upload any terminal input arrives (pointer motion with no button held is not input), a focus-taking layer is open at
> any point, or marked text is present at either end or when the audio is handed over for upload. A missed permission
> prompt can still receive Enter.

Current second paragraph of the detail:

> Otherwise paste the preamble, a space, the shell-safe host path and a trailing space in one ordinary terminal paste,
> bracketed when enabled. If the status is unknown, stop there. Follow the paste with Enter (`\r`) only if the status is
> known, and from when Send stops capture (including draining the final audio buffer, or from handoff on the ten-minute
> automatic send) through upload completion, no terminal input arrived, no focus-taking layer was open or opened and no
> marked text was present at either end or when the audio was handed over for upload. If the microphone fails after Send
> and the user resumes the saved recording (R-PPJJJ), only the next Send counts, or the handoff if it reaches the
> ten-minute limit.

Proposed: that paragraph as it is, followed by a new one:

> Pointer motion with no button held does not count as terminal input, also when the program asked to hear about it. The
> pointer can cross a terminal that the user is not using (R-KAMR0).

`enforced_by` gains the new test in `crates/gui/farhelm-gui/src/terminal/attachments/tests.rs`. `spec-lore/HISTORY.md`
gains an entry with the date, the finding's name, the maintainer's choice and the approval of this wording.

**R-V21EK** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), PR 8. Follows from the outcome, which ends the gap
that this rule accepts. The text gets stricter. The detail's first paragraph stays.

Current summary:

> R-V21EK: A host value drawn alone is its own text element or a `HostSentence` of its own; where it wraps on an
> approval card it is always the sentence, as it is on a directly integrated agent's surface (R-67S0N). A `HostSentence`
> puts each host value in a left-to-right isolate, except that an approval card's prose drawn alone keeps its own
> direction inside its isolate.

Proposed summary:

> R-V21EK: A host value drawn alone is its own text element or a `HostSentence` of its own; where it wraps on an
> approval card it is always the sentence, as it is on a directly integrated agent's surface (R-67S0N). A `HostSentence`
> puts each host value in a left-to-right isolate, except that an approval card's prose drawn alone keeps its own
> direction inside its isolate. Wrapped rows stand in reading order, whatever the text's direction.

Current second paragraph of the detail:

> An approval card's wrapping values need the isolate: without it, Linux draws a wrapped right-to-left line outside its
> box. Accepted there until the desktop app ships for Linux: the wrapped lines of a right-to-left text stand in reverse
> order. The card's prose drawn alone (messages, names, titles and the reason an answer was refused) goes in an isolate
> that takes the direction of the value's first letter (U+2068), the direction it has when drawn alone. Left to right,
> the words around a file name in a Hebrew or Arabic message would trade places, and the card would say something the
> user did not agree to. Commands, flags and addresses stay left to right.

Proposed second and third paragraphs:

> Wrapped rows of host text stand in reading order: the first row holds the words read first, and a right-to-left value
> reorders only within each row. This holds in a host sentence and for a value drawn alone.
>
> An approval card's commands, flags and addresses need the isolate to stay left to right whatever letter they start
> with. The card's prose drawn alone (messages, names, titles and the reason an answer was refused) goes in an isolate
> that takes the direction of the value's first letter (U+2068), the direction it has when drawn alone. In a
> left-to-right one, the words around a file name in a Hebrew or Arabic message would trade places, and the card would
> say something the user did not agree to.

`enforced_by` gains the new test in `crates/gui/farhelm-gui/src/host_text.rs` and that file's
`on_macos_core_text_keeps_a_sentence_flowing_and_its_host_parts_isolated`. The module's history in
`spec-lore/crates/gui/farhelm-gui/src/components/HISTORY.md` gains an entry: the maintainer chose on 2026-12-24 to fix
the wrapping now, which ends the accepted gap recorded there the same day.

### Concerns

- R-3BX7G (what helm and supervisor exchange): yes, narrowly. A cell that could not be sent before now goes out, in a
  form every client already accepts. The messages, their fields, their checks and the version stay. Contract:
  `crates/farhelm-proto/src/grid/CONTRACT.md` (R-VMZVR, R-29ZYE).
- R-6D400 (terminal and agent hosts): yes, narrowly. Frames, hellos, adoption and snapshots stay. After an update,
  output replayed from a host's journal goes through the corrected delete, so characters it blanked before stay.
  Contract: `crates/terminal-host/SPEC.md`, whose host never reads the output.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (what survives a restart): no. No schema, format or default changes. A saved snapshot that holds the wide
  digit becomes viewable.
- R-QMPWJ (sessions from older builds): no. Nothing they hand over is refused, and no path moves.
- R-C5698 (installer and updater): no.
- Does an older or newer component see something else? Only the one cell named at R-3BX7G.
- Does it change what survives a restart, or what a running session needs after an update? No.
- Does it change the installer's or updater's layout, the Mac bundle or the release site? No.
- Does it change the CLI surface agents are taught, or what an agent sees in its terminal? No CLI change. A program in a
  terminal gets existing messages at better times: focus lost on a tab switch, and fewer wheel steps from small
  movements. Contract: R-CAP7W.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? Yes, for approvals.
  It loosens a guard on the automatic Enter after dictation (R-D30DP). The outcome settles the behavior, and the
  maintainer approved the wording. The rest is no.
- Does it add a branch per agent or provider? No.

## Release note

No release note needed.
