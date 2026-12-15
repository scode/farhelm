# CONTRACT/keyboard-focus.md R-DK175 enumerates its exceptions (R-M8STH, R-W310D) while omitting R-JV4T2 (shortcut-opened Rename returns to terminal via ReturnTo::Home)

Reviewed commit: 9b1e8212da685f906bcd4a542def3b6f3e76f4fc

## TLDR

The focus rulebook (R-DK175) was updated to list its exceptions explicitly so other rules do not silently override it
(per R-ZQNZD), but it lists only R-M8STH and R-W310D and omits R-JV4T2 (shortcut-opened Rename always returning focus to
the terminal even when a sidebar control held focus).

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### CONTRACT/keyboard-focus.md R-DK175 enumerates its exceptions (R-M8STH, R-W310D) while omitting R-JV4T2 (shortcut-opened Rename returns to terminal via ReturnTo::Home)

Reviewer record `dialogs-focus-and-rename/f6` (finding, log line 6); location: `CONTRACT/keyboard-focus.md:93`.

Reviewed commit: 9b1e8212da685f906bcd4a542def3b6f3e76f4fc Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The focus rulebook (R-DK175) was updated to list its exceptions explicitly so other
rules do not silently override it (per R-ZQNZD), but it lists only R-M8STH and R-W310D and omits R-JV4T2
(shortcut-opened Rename always returning focus to the terminal even when a sidebar control held focus). Details: In
commit `9b1e8212da685f906bcd4a542def3b6f3e76f4fc`, `CONTRACT/keyboard-focus.md:92-93` and `473-476` added an explicit
exception list to R-DK175: `(exceptions in detail: R-M8STH, R-W310D)` and
`Exceptions: Escape on a session-header confirmation returns focus to the terminal even when the header button held focus (R-M8STH, R-RDWSH; Cancel still follows this rule), and Keep editing or Escape on the Templates editor's unsaved-changes question moves focus to the Name field when focus was outside the editor before the question opened (R-W310D; when focus was inside the editor, it still follows this rule).`
Under R-ZQNZD (`CONTRACT/keyboard-focus.md`: "Focus details stated elsewhere (where a control starts with focus, where a
dialog returns it) apply these rules and never override them"), an unlisted departure from R-DK175 is a spec conflict.
However, `CONTRACT/desktop-chrome-and-ui.md` R-JV4T2 (`closing that dialog returns focus to the terminal`), implemented
via `ReturnTo::Home` in `crates/gui/farhelm-gui/src/session_list/rename.rs:311` (and documented in
`crates/gui/farhelm-gui/src/focus.rs:1865-1867`, tested in
`crates/gui/farhelm-gui/src/session_list/rename/tests.rs:183-195`), unconditionally returns focus to the open session's
terminal on every close (Save, Cancel, Close, Escape), even when a sidebar button or row held focus when the Rename
shortcut was pressed. Verify by comparing `CONTRACT/keyboard-focus.md:92-93, 473-476` against
`CONTRACT/desktop-chrome-and-ui.md` R-JV4T2 and `crates/gui/farhelm-gui/src/session_list/rename.rs:311`. Fix by adding
R-JV4T2 (and noting naming mode if applicable, or aligning R-JV4T2 with R-DK175) to R-DK175's exceptions list in
`CONTRACT/keyboard-focus.md` (and noting the exception in R-JV4T2, as done for R-M8STH and R-RDWSH).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `dialogs-focus-and-rename/f6` (finding), group `dialogs-focus-and-rename`, findings log line 6
