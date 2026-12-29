# History: crates/gui/farhelm-gui/src/components

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-29 (R-5AS7H) A silent Copy button left the user guessing whether the click landed. Plan
  `shared-control-feedback` chose the details bar's brief label and accessible name. The same id can serve a new
  connection error on retry, so a confirmation belongs to the text that was copied.

- 2026-12-28 (R-XY93X) In plan `safe-approval-return` the maintainer chose to judge exits by what they erase. In the
  credential editor, either Cancel or ‹ Credentials can throw away a typed name or token just as Discard can on another
  page. The user can still choose either exit deliberately.

- 2026-12-26 (R-FD7CR) The launcher decides whether Enter can launch after a chip applies its choice. See the
  maintainer's decision on higher permissions under R-YPHS5 in the root history.

- 2026-12-26 (R-3K9DF) On 2026-12-24 the maintainer chose the rebuild in `slash-menu-keeps-the-pick`. A returned message
  can come from an agent's replay, so spell out hidden characters in its first slash word. Send that spelling as shown.
  Excluding names that need spelling out lets Tab write command names literally. A separate escaped copy shows even a
  direction override after a space in an old command name. This replaces the guesses about where the name ended
  (2026-12-14) and keeps the user's joined emoji intact.

- 2026-11-15 (R-SAQ39): the maintainer decided that every clock time the app shows is the viewer's local time; before
  that, the old app wrote all of these times except "None found · checked HH:MM" in UTC and said so; source: I0176.1,
  I0176.2.
- 2026-11-16 (R-FAKFJ): the migration's orchestrator decided that re-reading the time zone starts no timer and adds no
  wakeup to an idle app (dated in `crates/gui/farhelm-gui/src/local_time.rs`'s module docs; the old spec gave no date);
  source: I0177.2.
- 2026-12-08 (R-20AN9, R-WFSDX): decided that the sequence pill fades in over 200 ms at full size without scaling,
  settling the open question between P0132.12 (fade and scale) and I0172.2 (fade only; I0861.9 said no entrance);
  source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-13 (R-3K9DF): the direct-agent editor's raw read-back is narrowed to command names Farhelm wrote into the
  editor; typed and pasted text stays literal. See the direct_agent history entry of the same date. Source: PR 2 of the
  `slash-command-selection` plan, executing the triage decision on `trailing-slash-pasted-command.md`.
- 2026-12-21 (R-3K9DF): in `direct-agent-readable-replies` the accessible name gives the full escaped path so a screen
  reader can distinguish files whose shortened paths look alike (R-Z6HX9). The shortened spelling is for display and
  transcript copy only.
- 2026-12-24 (R-P2FZ3, R-N5DRS): the prompt's block caret reads which side of a soft wrap it is on from Kit's
  `cursor_layout`, a public function hidden from Kit's documentation. Decided on the maintainer's behalf by the landing
  monitor, for this function and this purpose only. The alternatives were the thin stroke at that position, waiting for
  Kit, and a fork of it. The exact pin and `the_block_caret_follows_kits_own_over_every_wrap` are what make it
  acceptable. Source: the answered block in plan `direct-agent-compact-prompt`.
- 2026-12-24 (R-99X1Y, R-07RYQ): the maintainer decided to reveal invisible characters "except inside real emoji", so
  the escape table grew from Unicode's format category to everything Unicode says to draw as nothing. That took a second
  test. Whether a selector belongs to an emoji cannot be read from the selector alone, and the per-character test also
  judges custom agents and templates saved earlier. The planner kept that test as it was for refusing and stripping, and
  gave showing one that reads the whole string; source: triage outcome `invisible-characters-unescaped-in-approvals.md`,
  planned in `approvals-show-hidden-text`.
- 2026-12-24 (R-V21EK): the maintainer decided to make long Hebrew and Arabic text in approvals visible now, "about 20
  lines", and to leave proper right-to-left wrapping for before a Linux release. The planner took the left-to-right
  isolate that a host sentence already has, because GPUI's wrapping expects glyphs from left to right and the Linux
  shaper gives those of a right-to-left line from right to left. The price is that the wrapped lines of such a text
  stand in reverse order. Building it showed a second price: left to right, a Hebrew message that names two files shows
  them swapped, even on one line and on macOS. So prose on a card has an isolate that goes by the value's first letter,
  which keeps the direction it had before, and only commands, flags and addresses are left to right. The rule now also
  says where a value on its own has to be a host sentence; a directly integrated agent's surface already did that, and
  other places may. Source: triage outcome `approval-hides-right-to-left-prompt.md`, planned in
  `approvals-show-hidden-text`.
- 2026-12-24 (R-3K9DF): the maintainer approved the second exception, for the launcher fields that R-YQCPT names. It
  writes down what Clone's fields, the command line and the Custom permission flags already did, and covers New's folder
  and Replace with's session name, which R-YQCPT gained that day. Source: planning question `new-folder-after-edit` of
  `folders-stay-with-their-machine`.
- 2026-12-24 (R-3K9DF): the second exception also covers the template editor's edited fields, following the maintainer's
  answer to planning question `typed-code-in-message` of `direct-composer-keys`: a code that stands as text becomes its
  character once the field is edited, as in the launcher's other fields.
- 2026-12-24 (R-V21EK): the maintainer decided to fix right-to-left wrapping now instead of before a Linux release: "Fix
  them all", with it named as "the largest, at about 250 lines". That ends the gap accepted the same day, above. A patch
  layer in the vendored GPUI picks the rows in reading order, so a value drawn alone now stays inside its box on Linux
  too, and the approval card's isolate is needed only for direction. Rows are made of the glyphs already shaped for the
  whole line, because a row cut out of the text would have lost the isolate opened on an earlier one. Source: triage
  outcome `right-to-left-paragraph-lines-reversed.md`, planned in `terminal-scrolls-and-draws`.

## How the port compared with the old app

- undated (R-20AN9, R-WFSDX): the old sequence pill came in with `launch-sequence-enter`, a 200 ms ease-out fade that
  also scaled the pill up from 96%; the port draws the fade only, recorded as "a deviation from the old entrance, to
  surface to the maintainer", an open item the old spec carried in its text; source: I0171.2, I0172.2.
- undated (R-R29H5): the old escalation banner slid with `translateY(-12px)`; the port uses a layout offset; source:
  I0172.1.
- undated (R-QM4AY): the old terminal scrollbar faded in over 100 ms and out over 800 ms; the port does not reproduce
  it; source: I0172.3.
- undated (R-ZXHK1): the theme tokens were copied from the old app's stylesheet (`app.css` of the removed `farhelm-ui`
  crate at reference commit `24bc0580`); source: I0158.13.
- undated (R-2ZY9Q, R-4QMTF, R-8AQQD): the scroll stops took the old app's inset ring and its browser's scroll keys;
  WebKit kept an element with `tabindex="0"` in plain Tab's order whatever the Keyboard navigation setting, and scrolled
  the container around a focused control, also on Up and Down from a button and on into outer containers once the region
  reached its end; the port keeps the arrows and Space for the control; source: I0158.6, I0158.11, I0158.12.
- undated (R-73S9R): the old Trash dialog's global confirmation was the same old scrolling region the notices stop
  reproduces; source: I0158.10.
- undated (R-V21EK, R-99X1Y): host-text isolation is the Unicode form of the old app's isolated spans (`dir="ltr"`,
  `unicode-bidi: isolate`), and the old terminal-link disclosure escaped Unicode's whole format category; source:
  I0153.1, I0153.5.
- undated (R-BN6N3): GPUI Kit's scope (`Root`, text inputs and named primitives) is what the GPUI prototype used;
  source: I0161.1.
- undated (R-YHQG8, R-3Z621): the old spec enforced the animation-time rules with an enumerated list of tests; those
  names now sit on the rules' `enforced_by` lines; source: I0174.1.
- 2026-12-11 (R-3K9DF): the detail names one place an escaped spelling goes into a field the user edits: a directly
  integrated agent's command or choice completed into its prompt editor, read back to the raw value when sent (R-51AQN,
  R-67S0N); source: the landing monitor's fix for the `acp-slash-commands` plan's landing spec-compliance review.
- 2026-12-11 (R-KNSJK, R-2ZY9Q, R-PQ114): the `acp-attachment-limit` spec review caught wording that made the scroll box
  and dialog body sound like the only uses of the shared scroll stop. A direct agent's permission details use
  `components::scroll_stop` directly. The same keyboard rules apply, as `the_ask_bar_shows_the_whole_call_it_asks_about`
  checks with End.
- 2026-12-14 (R-3K9DF): the summary says a direct agent's prompt editor shows completed and restored command names
  escaped and sends them under the detail's exception; the detail says a restored name is the whole command name, words
  after a space included, and that where Farhelm has no record of where an older prompt's name ends, every such
  character the name could hold goes in escaped, the user's own included (R-67S0N, R-51AQN); source: PR 01 of the
  `prompt-history-drafts` plan.
- 2026-12-24 (R-PQ114): an approval card's scrolling boxes and values stopped taking focus from a press, following the
  maintainer's decision "Ignore stray input everywhere" and, for the cards, "Clicking a card button leaves the keyboard
  where it was" (R-EN4P4); source: the triage outcome `linux-card-answer-moves-focus-to-delete.md` and the
  `card-presses-hit-their-target` plan.
- 2026-12-25 (R-KNSJK): a dialog's scroll stop that has focus stays until focus leaves it. Before, it went as soon as
  the body held a tab stop again, as in the old app, and focus moved to the closest control. In Trash that could now be
  a Delete that asks nothing, since the end of a read no longer pauses those (R-3N7MJ); source: PR 5 of the
  `trash-counts-and-warnings` plan.
- 2026-12-24 (R-2ZY9Q): the rule gave an upload strip the status role so that a screen reader would announce a failure.
  The role never did that. Each failure line now has a live setting of its own, and the strip keeps the role because it
  holds a status. Source: the triage outcome `danger-banner-and-alerts-not-announced.md` and the
  `screen-readers-hear-changes` plan.
- 2026-12-26 (R-3K9DF): the `template-validation-and-stacking` plan made saving a template trim the model ID even when
  nobody edited it. That narrows the byte-for-byte guarantee for an untouched field. The editor still trims the raw ID
  after reading back any escaped characters.
