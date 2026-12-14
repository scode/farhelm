# CONTRACT/templates.md R-W310D lists Duplicate as an example of a control outside the editor, contradicting code, R-1AB5B, and leave_tests.rs

Reviewed commit: 9b1e8212da685f906bcd4a542def3b6f3e76f4fc

## TLDR

The Templates product spec (R-W310D) contradicts the implemented behavior and test suite by listing the Duplicate button
as an example of a control outside the editor that falls back to the Name field on Keep editing/Escape, even though
Duplicate sits inside the editor and keeps focus on itself on Linux.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### CONTRACT/templates.md R-W310D lists Duplicate as an example of a control outside the editor, contradicting code, R-1AB5B, and leave_tests.rs

Reviewer record `dialogs-focus-and-rename/f5` (finding, log line 5); location: `CONTRACT/templates.md:381`.

Reviewed commit: 9b1e8212da685f906bcd4a542def3b6f3e76f4fc Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The Templates product spec (R-W310D) contradicts the implemented behavior and test suite
by listing the Duplicate button as an example of a control outside the editor that falls back to the Name field on Keep
editing/Escape, even though Duplicate sits inside the editor and keeps focus on itself on Linux. Details: In
`CONTRACT/templates.md:379-383` (edited in commit `9b1e8212da685f906bcd4a542def3b6f3e76f4fc`), R-W310D states: "Choosing
Keep editing or pressing Escape returns focus to where it was before the question opened (R-DK175) when that control is
inside the editor, and otherwise moves focus to the Name field (for example, after clicking another template row, New,
Duplicate, or Close when that click gave focus to a control outside the editor; a press that focused no control, as a
macOS click, is judged by where focus was as the press began)." However, `Duplicate` (`templates-duplicate`) is rendered
in `Editor::footer` (`crates/gui/farhelm-gui/src/templates/editor.rs:1166-1169, 1362-1383`), inside `self.pane_focus`.
Consequently, on Linux (`click_focuses_controls == true`), clicking `Duplicate` focuses `Duplicate` (inside the editor),
and Keep editing/Escape returns focus to `Duplicate` rather than the Name field — as explicitly stated in
`crates/gui/farhelm-gui/src/templates/dialog.rs:26-27` ("a Linux click on Duplicate... and to the name field when it was
outside (a Linux click on another row, New or Close)"), `crates/gui/farhelm-gui/src/templates/INTERNALS.md:575`
(R-1AB5B), and asserted in `crates/gui/farhelm-gui/src/templates/leave_tests.rs:84-86, 138-145`. Verify by reading
`CONTRACT/templates.md:381` alongside `templates/editor.rs:1166-1169` and `templates/leave_tests.rs:138-145`. Fix by
removing "Duplicate, " from the outside-editor example list in `CONTRACT/templates.md:381` (leaving "another template
row, New, or Close").

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `dialogs-focus-and-rename/f5` (finding), group `dialogs-focus-and-rename`, findings log line 5
