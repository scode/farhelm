# The caret jumps in an untouched Rename field when something else renames the session

Reviewed commit: 3f43f94222623e3d1026027cdf622e72550ca6da

## TLDR

The user opens Rename and moves the caret to the place in the title they want to change, but hasn't typed yet. If an
agent or a command renames the session at that moment, the field takes the new title and the caret jumps to its start.
The next letters land there. The dialog that asks for a name after a quick launch does the same.

## Details

Bucket: `other`. It needs a rename in a short moment, and the wrong text is visible and easily corrected.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `naming-dialog-loses-selection-on-rename.md` has the same cause, but its outcome covers only a name that was fully
  selected. PR 1 of its plan, `plans/queue/tests-launcher-and-templates.md`, selects the new title again in that case,
  and lists ordinary Rename and a change to `DraftInput` under "Not built".
- No TODO.md, BUGS.md or `TRIAGE_OUTCOMES.md` entry covers it.

Location: `crates/gui/farhelm-gui/src/session_list/rename.rs:439` (`RenameEditor::pushed`) and
`crates/gui/farhelm-gui/src/drafts.rs:291` (`DraftInput::follow`)

`pushed` hands every pushed title to `follow`. While the user hasn't changed the text, a different title replaces the
field's whole text through `TextInputState::set_text` (`components/text_input.rs:782`), which calls GPUI Kit's
`set_value`. That resets the selection: to the start in a multi-line field, which the title field is underneath
(`new_keeping_line_breaks`), and to the end in a single-line one. Moving the caret or selecting text doesn't count as a
change, so the field still follows. Renaming a group uses the same editor.

A push that leaves the title as it is does nothing, and once the user has typed, the field no longer follows.

What the rules say: following the new title is intended (R-67WK1). R-W077Z (`CONTRACT/sessions-lifecycle.md`) says that
the editor's "draft, selection, composition and source identity survive listing updates". R-RBT5F has text, caret and
focus stay during a refresh, for what the user is typing. No rule says what happens to the caret when an untouched field
takes a new title.

Verify: in `session_list/rename/tests.rs`, open Rename on "old", press End, push the title "older" and type "x". By
reading, the field then holds "xolder". `an_untouched_draft_follows_a_pushed_rename_and_a_touched_one_does_not` types a
letter after such a push but checks only that the text changed.

Fix: this needs a small decision. One option is to keep the caret when following: at the end if it was at the end,
otherwise at the same distance from the start, limited to the new text. The other is to count a moved caret as the start
of an edit and stop following, which would leave the old title in the field. The first keeps R-67WK1 as it is. Doing it
in `DraftInput::follow` would also cover the settings fields that follow pushes, whose caret jumps to the end today.
Best done after PR 1 of the plan, which changes the same function.

Confidence: confirmed from source, including Kit's `set_value` in gpui-base 1.1.0. Not confirmed: how often a rename
arrives in that moment. An agent that renames its own session soon after a quick launch is the likeliest case.

Possible cover: none found. R-67WK1 asks the untouched field to follow, but says nothing about the caret.
