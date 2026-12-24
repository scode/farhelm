# The test that a bad wrapper prefix's refusal is explained passes whatever the message says

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. A test meant to prove that the template editor explains why a bad wrapper prefix
cannot be saved would still pass if the message were about something else, because the words it looks for are the
field's own label.

## Details

Bucket: `other`. Test defect with no product defect behind it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-4/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/templates/editor_tests.rs:2324`

a_wrapper_prefix_that_does_not_parse_refuses_save (crates/gui/farhelm-gui/src/templates/editor_tests.rs:2303-2325)
specifies that the status line gives the reason. It asserts that a status line is drawn and that the painted text
contains `Wrapper prefix`. The open Wrapper prefix field always paints that label
(crates/gui/farhelm-gui/src/templates/editor.rs, spec for Field::Wrapper, drawn by labelled_input in editor/rows.rs), so
the second assertion holds whatever the status says. The save being withheld and some status being shown are really
checked. unfinished_text_refuses_saving (fields_tests.rs:293-324) checks only that the reason starts with a capital
letter, so the wording and field are not pinned in either place. Source inspection only.

Fix: compare the text of templates-editor-status with the parser's capitalized reason.

Confidence: confirmed from source.
