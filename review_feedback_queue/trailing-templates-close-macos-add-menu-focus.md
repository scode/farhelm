# Clicking Templates Close on macOS while focus is in the inline "+ Add field" menu returns focus to the dialog container on Keep editing/Escape

Reviewed commit: 9b1e8212da685f906bcd4a542def3b6f3e76f4fc

## TLDR

On macOS, if you have unsaved edits in the Templates editor, open "+ Add field", focus one of its field buttons, and
click the dialog's Close (×) button, choosing Keep editing or pressing Escape leaves focus stranded on the dialog
container rather than returning it to an editor control or the Name field.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Clicking Templates Close on macOS while focus is in the inline "+ Add field" menu returns focus to the dialog container on Keep editing/Escape

Reviewer record `dialogs-focus-and-rename/f4` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/templates/dialog.rs:592`.

Reviewed commit: 9b1e8212da685f906bcd4a542def3b6f3e76f4fc Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: On macOS, if you have unsaved edits in the Templates editor, open "+ Add field", focus
one of its field buttons, and click the dialog's Close (×) button, choosing Keep editing or pressing Escape leaves focus
stranded on the dialog container rather than returning it to an editor control or the Name field. Details: In
`crates/gui/farhelm-gui/src/templates/dialog.rs:370-388`, the header Close click handler calls
`editor.forget_add_menu()` (setting `self.add_open = false` in `crates/gui/farhelm-gui/src/templates/editor.rs:361-363`)
BEFORE calling `layers::dismiss(layer, window, cx)`. When the draft is dirty, `dismissal` calls
`ask_leave(Departure::Close, window, cx)` (`templates/dialog.rs:440-447`). On macOS (`click_focuses_controls == false`),
the click on Close did not focus Close and instead bubbled to `TemplatesDialog`'s container
(`keeps_focus_on_empty_click: false`), while `focus::note_click` (`focus.rs:1006-1007`) recorded `press_began` as the
focused `+ Add field` menu item handle. Inside `ask_leave` (`templates/dialog.rs:592-622`), `focused == top_container`,
so `held` resolves to `focus::focus_as_the_press_began(cx)` (the add-menu item). Because
`editor.contains(&held, window)` queries `self.pane_focus.contains(...)` against the last-drawn frame (before
`add_open = false` is rendered), it returns `true` and sets `question.returns_to(held)`
(`ReturnTo::Always(add_menu_item)`), while the leave question's `opener` is recorded as `dialog_container`. While the
leave question is open, the Templates dialog redraws without `templates-add-menu` (`add_open == false`). When the user
chooses Keep editing or presses Escape, `focus::return_to` (`focus.rs:1921-1955`) checks
`top.contains(&add_menu_item, window)`, finds it `false`, and falls back to `opener` — which is `dialog_container`
(which IS drawn, so `recover` never runs). Focus is therefore left on the dialog container itself rather than inside the
editor (`+ Add field` or Name), violating R-W310D (`CONTRACT/templates.md`) and R-1AB5B
(`crates/gui/farhelm-gui/src/templates/INTERNALS.md`). Verify in a `leave_tests.rs` test under
`set_click_focuses_controls(false)` by opening an unsaved draft, opening `+ Add field`, focusing an add-menu item via
Tab, clicking `templates-close`, then clicking `prompt-cancel` (or pressing Escape) and checking `focused_id(cx)`. Fix
by either checking in `ask_leave` (or `Editor::contains`) whether the control belonged to a just-closed add menu and
falling back to `&self.add_focus` (or `name`), or deferring `forget_add_menu()` until the departure proceeds rather than
mutating `add_open` before `ask_leave` runs (or when `forget_add_menu` closes the menu, recording `&self.add_focus` as
the return target if `held` was in the add menu).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `dialogs-focus-and-rename/f4` (finding), group `dialogs-focus-and-rename`, findings log line 4
